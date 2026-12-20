use super::*;

#[derive(Clone)]
pub(crate) struct Peer {
  pub(crate) build: Arc<str>,
  pub(crate) heartbeat: Duration,
  pub(crate) orchestrator: Orchestrator,
  pub(crate) shutdown: Arc<Notify>,
  pub(crate) token: Arc<Token>,
}

impl Peer {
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

  async fn execute(
    orchestrator: Orchestrator,
    request: Option<CommandId>,
    command: Command,
    id: u64,
    sender: mpsc::UnboundedSender<Outgoing>,
  ) {
    let outgoing = match orchestrator.execute(request, command).await {
      Ok(response) => ServerMessage::Response { id, response }.into(),
      Err(error) => Outgoing::error(id, &error),
    };

    sender.send(outgoing).ok();
  }

  async fn forward(
    orchestrator: Orchestrator,
    after: u64,
    id: u64,
    sender: mpsc::UnboundedSender<Outgoing>,
  ) {
    let Subscription {
      mut notices,
      records,
      tails,
    } = match orchestrator.subscribe(after) {
      Ok(subscription) => subscription,
      Err(error) => {
        sender.send(Outgoing::error(id, &error)).ok();
        return;
      }
    };

    let replay = records
      .into_iter()
      .map(ServerMessage::Event)
      .chain(tails.into_iter().map(|tail| ServerMessage::Tail { tail }))
      .chain([ServerMessage::Response {
        id,
        response: Response::Done,
      }]);

    for message in replay {
      if sender.send(message.into()).is_err() {
        return;
      }
    }

    loop {
      let message = match notices.recv().await {
        Ok(Notice::Event(record)) => ServerMessage::Event(record),
        Ok(Notice::Update(update)) => ServerMessage::Update { update },
        Err(_) => {
          sender.send(Outgoing::Close).ok();
          return;
        }
      };

      if sender.send(message.into()).is_err() {
        return;
      }
    }
  }

  async fn read(
    &self,
    mut stream: SplitStream<WebSocketStream<TcpStream>>,
    sender: mpsc::UnboundedSender<Outgoing>,
  ) -> Result {
    let mut tasks = JoinSet::new();

    loop {
      tokio::select! {
        Some(_) = tasks.join_next() => {}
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

          match serde_json::from_str::<ClientMessage>(&text)
            .context(error::ClientMessageDeserialize)?
          {
            ClientMessage::Command {
              command,
              id,
              request,
            } => {
              tasks.spawn(Self::execute(
                self.orchestrator.clone(),
                request,
                command,
                id,
                sender.clone(),
              ));
            }
            ClientMessage::Shutdown { id } => {
              sender
                .send(
                  ServerMessage::Response {
                    id,
                    response: Response::Done,
                  }
                  .into(),
                )
                .ok();

              self.shutdown.notify_one();
            }
            ClientMessage::Subscribe { after, id } => {
              tasks.spawn(Self::forward(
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
  }

  pub(crate) async fn serve(self, stream: TcpStream) -> Result {
    let bearer = format!("Bearer {}", self.token);

    let websocket =
      tokio_tungstenite::accept_hdr_async(stream, |request: &_, response| {
        Self::authorize(&bearer, request, response)
      })
      .await
      .context(error::Handshake)?;

    let (sink, stream) = websocket.split();

    let (sender, receiver) = mpsc::unbounded_channel();

    sender
      .send(
        ServerMessage::Hello(Hello {
          build: self.build.to_string(),
          pid: std::process::id(),
          version: env!("CARGO_PKG_VERSION").into(),
        })
        .into(),
      )
      .ok();

    tokio::select! {
      result = Self::write(sink, receiver, self.heartbeat) => result,
      result = self.read(stream, sender) => result,
    }
  }

  async fn write(
    mut sink: SplitSink<WebSocketStream<TcpStream>, Message>,
    mut receiver: mpsc::UnboundedReceiver<Outgoing>,
    heartbeat: Duration,
  ) -> Result {
    let mut interval = tokio::time::interval(heartbeat);

    interval.tick().await;

    loop {
      let message = tokio::select! {
        outgoing = receiver.recv() => {
          let Some(Outgoing::Message(message)) = outgoing else {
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
