use super::*;

#[derive(Clone)]
pub struct Client {
  hello: Hello,
  next: Arc<AtomicU64>,
  pending: Pending,
  sender: mpsc::UnboundedSender<ClientMessage>,
}

impl Client {
  async fn call<T: TryFrom<Response, Error = Response>>(
    &self,
    command: Command,
  ) -> Result<T> {
    Self::payload(self.execute(command).await?)
  }

  pub async fn cleanup(&self) -> Result<CleanupId> {
    self.call(Command::Cleanup).await
  }

  pub async fn connect(
    address: SocketAddr,
    token: &str,
  ) -> Result<(Self, mpsc::UnboundedReceiver<Notification>)> {
    let mut request = format!("ws://{address}")
      .into_client_request()
      .context(error::Connect { address })?;

    request.headers_mut().insert(
      header::AUTHORIZATION,
      format!("Bearer {token}").parse().context(error::Token)?,
    );

    let timeout = HEARTBEAT * 2;

    let (websocket, hello) = tokio::time::timeout(timeout, async {
      let config = WebSocketConfig::default()
        .max_frame_size(None)
        .max_message_size(None);

      let (mut websocket, _) =
        match tokio_tungstenite::connect_async_with_config(
          request,
          Some(config),
          false,
        )
        .await
        {
          Err(tungstenite::Error::Io(source)) => {
            return Err(source).context(error::Unreachable { address });
          }
          result => result.context(error::Connect { address })?,
        };

      let hello = Self::read_hello(address, &mut websocket).await?;

      Ok::<_, Error>((websocket, hello))
    })
    .await
    .ok()
    .context(error::ConnectTimeout { address })??;

    let (sender, outgoing) = mpsc::unbounded_channel();

    let (notify, notifications) = mpsc::unbounded_channel();

    let pending = Pending::open();

    tokio::spawn(Self::drive(
      websocket,
      outgoing,
      pending.clone(),
      notify,
      timeout,
    ));

    Ok((
      Self {
        hello,
        next: Arc::default(),
        pending,
        sender,
      },
      notifications,
    ))
  }

  pub async fn create_automation(
    &self,
    spec: AutomationSpec,
    thread: Option<ThreadId>,
  ) -> Result<AutomationId> {
    self.call(Command::CreateAutomation { spec, thread }).await
  }

  pub async fn create_thread(
    &self,
    project: ProjectId,
    title: &str,
    placement: Placement,
  ) -> Result<ThreadId> {
    self
      .call(Command::CreateThread {
        placement,
        project,
        title: title.into(),
      })
      .await
  }

  async fn drive<S: AsyncRead + AsyncWrite + Unpin>(
    websocket: WebSocketStream<S>,
    mut outgoing: mpsc::UnboundedReceiver<ClientMessage>,
    pending: Pending,
    notify: mpsc::UnboundedSender<Notification>,
    timeout: Duration,
  ) {
    let (mut sink, mut stream) = websocket.split();

    let deadline = tokio::time::sleep(timeout);

    tokio::pin!(deadline);

    loop {
      tokio::select! {
        () = &mut deadline => break,
        message = outgoing.recv() => {
          let Some(message) = message else {
            break;
          };

          let message =
            Message::text(serde_json::to_string(&message).unwrap());

          if sink.send(message).await.is_err() {
            break;
          }
        }
        message = stream.next() => {
          let Some(Ok(message)) = message else {
            break;
          };

          deadline.as_mut().reset(tokio::time::Instant::now() + timeout);

          let Message::Text(text) = message else {
            continue;
          };

          let Ok(message) = serde_json::from_str::<ServerMessage>(&text) else {
            break;
          };

          let (id, result) = match message {
            ServerMessage::Error { id, message } => (id, Err(message)),
            ServerMessage::Event(record) => {
              notify.send(Notification::Event(record)).ok();
              continue;
            }
            ServerMessage::Hello(_) => continue,
            ServerMessage::Response { id, response } => (id, Ok(response)),
            ServerMessage::SetupTail { tail } => {
              notify.send(Notification::SetupTail(tail)).ok();
              continue;
            }
            ServerMessage::Tail { tail } => {
              notify.send(Notification::Tail(tail)).ok();
              continue;
            }
            ServerMessage::Update { update } => {
              notify.send(Notification::Update(update)).ok();
              continue;
            }
          };

          pending.complete(id, result);
        }
      }
    }

    pending.close();
  }

  pub async fn execute(&self, command: Command) -> Result<Response> {
    self
      .request(|id| ClientMessage::Command { command, id })
      .await
  }

  pub async fn fork_thread(
    &self,
    thread: ThreadId,
    run: Option<RunId>,
  ) -> Result<ThreadId> {
    self
      .call(Command::ForkThread {
        maker: None,
        run,
        thread,
      })
      .await
  }

  pub async fn harnesses(&self) -> Result<Vec<HarnessInfo>> {
    self.call(Command::Harnesses).await
  }

  #[must_use]
  pub fn hello(&self) -> &Hello {
    &self.hello
  }

  pub async fn open_project(&self, root: &Utf8Path) -> Result<ProjectId> {
    self.call(Command::OpenProject { root: root.into() }).await
  }

  pub async fn open_scratch(&self) -> Result<ProjectId> {
    self.call(Command::OpenScratch).await
  }

  fn payload<T: TryFrom<Response, Error = Response>>(
    response: Response,
  ) -> Result<T> {
    T::try_from(response)
      .map_err(|response| error::UnexpectedResponse { response }.build())
  }

  async fn read_hello<S: AsyncRead + AsyncWrite + Unpin>(
    address: SocketAddr,
    websocket: &mut WebSocketStream<S>,
  ) -> Result<Hello> {
    while let Some(message) = websocket.next().await {
      let Message::Text(text) = message.context(error::Connect { address })?
      else {
        continue;
      };

      let Ok(ServerMessage::Hello(hello)) = serde_json::from_str(&text) else {
        return error::Hello { address }.fail();
      };

      return Ok(hello);
    }

    error::ConnectionClosed.fail()
  }

  async fn request(
    &self,
    message: impl FnOnce(u64) -> ClientMessage,
  ) -> Result<Response> {
    let id = self.next.fetch_add(1, Ordering::Relaxed);

    let receiver = self.pending.insert(id)?;

    self
      .sender
      .send(message(id))
      .ok()
      .context(error::ConnectionClosed)?;

    receiver
      .await
      .ok()
      .context(error::ConnectionClosed)?
      .map_err(|message| error::Remote { message }.build())
  }

  pub async fn run(&self, command: Command) -> Result {
    self.call(command).await
  }

  pub async fn run_automation(
    &self,
    automation: AutomationId,
  ) -> Result<(ThreadId, RunId)> {
    self.call(Command::RunAutomation { automation }).await
  }

  pub async fn send(
    &self,
    thread: ThreadId,
    harness: Option<HarnessName>,
    text: &str,
    attachments: Vec<Attachment>,
    mode: SendMode,
  ) -> Result<RunId> {
    self
      .call(Command::Send {
        attachments,
        harness,
        mode,
        text: text.parse()?,
        thread,
      })
      .await
  }

  pub async fn shutdown(&self) -> Result {
    Self::payload(self.request(|id| ClientMessage::Shutdown { id }).await?)
  }

  pub async fn subscribe(&self, after: Option<u64>) -> Result {
    Self::payload(
      self
        .request(|id| ClientMessage::Subscribe { after, id })
        .await?,
    )
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    crate::fake_server::FakeServer,
    mikage_protocol::{Event, Record},
    tungstenite::{Bytes, protocol::Role},
  };

  #[tokio::test]
  async fn client() {
    let (listener, address) = FakeServer::listen().await;

    let thread = "00000000-0000-0000-0000-000000000000"
      .parse::<ThreadId>()
      .unwrap();

    let record = Record {
      at: None,
      event: Event::ThreadClosed { id: thread },
      sequence: 1,
    };

    let server = tokio::spawn({
      let record = record.clone();
      async move {
        let mut server = FakeServer::accept(&listener, "foo").await;

        server
          .expect(&ClientMessage::Command {
            command: Command::CloseThread { thread },
            id: 0,
          })
          .await;

        server
          .reply(ServerMessage::Error {
            id: 0,
            message: "bar".into(),
          })
          .await;

        server
          .expect(&ClientMessage::Subscribe { after: None, id: 1 })
          .await;

        server.reply(ServerMessage::Event(record)).await;

        server
          .reply(ServerMessage::Response {
            id: 1,
            response: Response::Done,
          })
          .await;

        server.close().await;
      }
    });

    let (client, mut notifications) =
      Client::connect(address, "foo").await.unwrap();

    assert_eq!(
      client.hello(),
      &Hello {
        build: "foo".into(),
        pid: 0,
        version: "bar".into(),
      },
    );

    assert_eq!(
      client
        .run(Command::CloseThread { thread })
        .await
        .unwrap_err()
        .to_string(),
      "server error: bar",
    );

    client.subscribe(None).await.unwrap();

    assert_eq!(
      notifications.recv().await.unwrap(),
      Notification::Event(record),
    );

    server.await.unwrap();

    assert_eq!(notifications.recv().await, None);

    assert_eq!(
      client
        .run(Command::CloseThread { thread })
        .await
        .unwrap_err()
        .to_string(),
      "connection closed",
    );
  }

  #[tokio::test(start_paused = true)]
  async fn connect_timeout() {
    let (_listener, address) = FakeServer::listen().await;

    let connect = Client::connect(address, "foo");

    tokio::pin!(connect);

    assert!(
      tokio::time::timeout(HEARTBEAT * 3 / 2, &mut connect)
        .await
        .is_err()
    );

    assert_eq!(
      connect.await.err().unwrap().to_string(),
      format!("timed out connecting to `{address}`"),
    );
  }

  #[tokio::test(start_paused = true)]
  async fn heartbeat() {
    let (client, server) = tokio::io::duplex(1024);

    let client =
      WebSocketStream::from_raw_socket(client, Role::Client, None).await;

    let mut server =
      WebSocketStream::from_raw_socket(server, Role::Server, None).await;

    let (_sender, outgoing) = mpsc::unbounded_channel();

    let (notify, mut notifications) = mpsc::unbounded_channel();

    tokio::spawn(Client::drive(
      client,
      outgoing,
      Pending::default(),
      notify,
      Duration::from_secs(2),
    ));

    let silence = Duration::from_millis(1500);

    assert!(
      tokio::time::timeout(silence, notifications.recv())
        .await
        .is_err()
    );

    server.send(Message::Ping(Bytes::new())).await.unwrap();

    assert!(
      tokio::time::timeout(silence, notifications.recv())
        .await
        .is_err()
    );

    assert_eq!(notifications.recv().await, None);
  }

  #[tokio::test]
  async fn large_event() {
    let (listener, address) = FakeServer::listen().await;

    let record = Record {
      at: None,
      event: Event::ThreadRenamed {
        id: ThreadId::generate(),
        title: "f".repeat(17 << 20),
      },
      sequence: 1,
    };

    let server = tokio::spawn({
      let record = record.clone();
      async move {
        let mut server = FakeServer::accept(&listener, "foo").await;

        server.reply(ServerMessage::Event(record)).await;

        server.drain().await;
      }
    });

    let (client, mut notifications) =
      Client::connect(address, "foo").await.unwrap();

    assert_eq!(
      notifications.recv().await,
      Some(Notification::Event(record)),
    );

    drop((client, notifications));

    server.await.unwrap();
  }

  #[tokio::test]
  async fn unreachable() {
    let address = std::net::TcpListener::bind("127.0.0.1:0")
      .unwrap()
      .local_addr()
      .unwrap();

    assert_eq!(
      Client::connect(address, "foo")
        .await
        .err()
        .unwrap()
        .to_string(),
      format!("failed to connect to `{address}`: is `mikage serve` running?"),
    );
  }
}
