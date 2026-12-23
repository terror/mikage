use super::*;

#[derive(Clone)]
pub(crate) struct Peer {
  pub(crate) build: Arc<str>,
  pub(crate) heartbeat: Duration,
  pub(crate) orchestrator: Orchestrator,
  pub(crate) stopping: watch::Sender<bool>,
  pub(crate) token: Arc<Token>,
}

impl Peer {
  const CAPACITY: usize = 1024;

  fn authorize(
    bearer: &str,
    request: &tungstenite::handshake::server::Request,
    response: tungstenite::handshake::server::Response,
  ) -> std::result::Result<
    tungstenite::handshake::server::Response,
    tungstenite::handshake::server::ErrorResponse,
  > {
    if request
      .headers()
      .get(header::AUTHORIZATION)
      .is_some_and(|value| value.as_bytes() == bearer.as_bytes())
    {
      Ok(response)
    } else {
      let mut error = tungstenite::handshake::server::ErrorResponse::new(None);

      *error.status_mut() = StatusCode::UNAUTHORIZED;

      Err(error)
    }
  }

  fn error(id: u64, error: &dyn std::error::Error) -> ServerMessage {
    ServerMessage::Error {
      id,
      message: ErrorChain(error).to_string(),
    }
  }

  async fn forward(
    orchestrator: Orchestrator,
    after: u64,
    id: u64,
    sender: mpsc::Sender<ServerMessage>,
  ) -> Result {
    let Subscription {
      mut notices,
      records,
      setups,
      tails,
    } = match orchestrator.subscribe(after) {
      Ok(subscription) => subscription,
      Err(error) => {
        sender.send(Self::error(id, &error)).await.ok();
        return Ok(());
      }
    };

    let replay = records
      .into_iter()
      .map(ServerMessage::Event)
      .chain(tails.into_iter().map(|tail| ServerMessage::Tail { tail }))
      .chain(
        setups
          .into_iter()
          .map(|tail| ServerMessage::SetupTail { tail }),
      )
      .chain([ServerMessage::Response {
        id,
        response: Response::Done,
      }]);

    for message in replay {
      if sender.send(message).await.is_err() {
        return Ok(());
      }
    }

    loop {
      let message = match notices.recv().await {
        Ok(Notice::Event(record)) => ServerMessage::Event(record),
        Ok(Notice::SetupTail(tail)) => ServerMessage::SetupTail { tail },
        Ok(Notice::Update(update)) => ServerMessage::Update { update },
        Err(_) => return error::Lagged.fail(),
      };

      match sender.try_send(message) {
        Ok(()) => {}
        Err(TrySendError::Closed(_)) => return Ok(()),
        Err(TrySendError::Full(_)) => return error::Lagged.fail(),
      }
    }
  }

  async fn read(
    &self,
    mut stream: SplitStream<
      WebSocketStream<impl AsyncRead + AsyncWrite + Unpin>,
    >,
    sender: mpsc::Sender<ServerMessage>,
  ) -> Result {
    let mut replies = JoinSet::<()>::new();

    let mut subscriptions = JoinSet::<Result>::new();

    loop {
      tokio::select! {
        () = self.stopped() => break,
        Some(_) = replies.join_next() => {}
        Some(result) = subscriptions.join_next() => {
          if let Ok(Err(error)) = result {
            return Err(error);
          }
        }
        message = stream.next() => {
          let Some(message) = message else {
            return Ok(());
          };

          let text = match message {
            Err(tungstenite::Error::Protocol(
              tungstenite::error::ProtocolError::ResetWithoutClosingHandshake,
            )) => return Ok(()),
            Err(tungstenite::Error::Io(error))
              if error.kind() == io::ErrorKind::ConnectionReset =>
            {
              return Ok(());
            }
            message => message.context(error::WebSocketReceive)?,
          };

          let text = match text {
            Message::Close(_) => return Ok(()),
            Message::Text(text) => text,
            _ => continue,
          };

          let message = match serde_json::from_str::<ClientMessage>(&text)
            .context(error::ClientMessageDeserialize)
          {
            Ok(message) => message,
            Err(error) => {
              let id = serde_json::from_str::<serde_json::Value>(&text)
                .ok()
                .and_then(|message| message.get("id")?.as_u64());

              let Some(id) = id else {
                return Err(error);
              };

              sender.try_send(Self::error(id, &error)).ok();

              continue;
            }
          };

          match message {
            ClientMessage::Command { command, id } => {
              let orchestrator = self.orchestrator.clone();

              let command = tokio::spawn(async move {
                orchestrator.execute(None, command).await
              });

              replies.spawn(Self::reply(command, id, sender.clone()));
            }
            ClientMessage::Shutdown { id } => {
              sender
                .try_send(ServerMessage::Response {
                  id,
                  response: Response::Done,
                })
                .ok();

              self.stopping.send_replace(true);
            }
            ClientMessage::Subscribe { after, id } => {
              subscriptions.spawn(Self::forward(
                self.orchestrator.clone(),
                after.unwrap_or_default(),
                id,
                sender.clone(),
              ));
            }
          }
        }
      }
    }

    drop((sender, subscriptions));

    replies.join_all().await;

    std::future::pending().await
  }

  async fn reply(
    command: JoinHandle<Result<Response, mikage_orchestration::Error>>,
    id: u64,
    sender: mpsc::Sender<ServerMessage>,
  ) {
    let message = match command.await {
      Ok(Ok(response)) => ServerMessage::Response { id, response },
      Ok(Err(error)) => Self::error(id, &error),
      Err(error) => ServerMessage::Error {
        id,
        message: format!("command did not finish: {error}"),
      },
    };

    sender.send(message).await.ok();
  }

  pub(crate) async fn serve(
    self,
    stream: impl AsyncRead + AsyncWrite + Unpin,
  ) -> Result {
    let bearer = format!("Bearer {}", self.token);

    let websocket = tokio::time::timeout(
      self.heartbeat * 2,
      tokio_tungstenite::accept_hdr_async(stream, |request: &_, response| {
        Self::authorize(&bearer, request, response)
      }),
    )
    .await
    .ok()
    .context(error::HandshakeTimeout)?
    .context(error::Handshake)?;

    let (sink, stream) = websocket.split();

    let (sender, receiver) = mpsc::channel(Self::CAPACITY);

    sender
      .try_send(ServerMessage::Hello(Hello {
        build: self.build.to_string(),
        pid: std::process::id(),
        version: env!("CARGO_PKG_VERSION").into(),
      }))
      .ok();

    tokio::select! {
      result = Self::write(sink, receiver, self.heartbeat) => result,
      result = self.read(stream, sender) => result,
    }
  }

  pub(crate) async fn stopped(&self) {
    self
      .stopping
      .subscribe()
      .wait_for(|stopping| *stopping)
      .await
      .ok();
  }

  async fn write(
    mut sink: SplitSink<
      WebSocketStream<impl AsyncRead + AsyncWrite + Unpin>,
      Message,
    >,
    mut receiver: mpsc::Receiver<ServerMessage>,
    heartbeat: Duration,
  ) -> Result {
    let mut interval = tokio::time::interval(heartbeat);

    interval.tick().await;

    loop {
      let message = tokio::select! {
        outgoing = receiver.recv() => {
          let Some(message) = outgoing else {
            break;
          };

          Message::text(serde_json::to_string(&message).unwrap())
        }
        _ = interval.tick() => Message::Ping(Bytes::new()),
      };

      sink.send(message).await.context(error::WebSocketSend)?;
    }

    sink.close().await.ok();

    Ok(())
  }
}
