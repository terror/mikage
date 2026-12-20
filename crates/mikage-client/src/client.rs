use super::*;

type Pending =
  Arc<Mutex<Option<HashMap<u64, oneshot::Sender<Result<Response, String>>>>>>;

#[derive(Clone)]
pub struct Client {
  hello: Hello,
  next: Arc<AtomicU64>,
  pending: Pending,
  sender: mpsc::UnboundedSender<ClientMessage>,
}

impl Client {
  pub async fn branches(
    &self,
    project: ProjectId,
  ) -> Result<(Vec<String>, Option<String>)> {
    match self.execute(Command::Branches { project }).await? {
      Response::Branches { branches, current } => Ok((branches, current)),
      response => error::UnexpectedResponse { response }.fail(),
    }
  }

  pub async fn cancel(&self, run: RunId) -> Result {
    self.done(Command::Cancel { run }).await
  }

  pub async fn close_thread(&self, thread: ThreadId) -> Result {
    self.done(Command::CloseThread { thread }).await
  }

  pub async fn commit(
    &self,
    thread: ThreadId,
    message: Option<String>,
    push: bool,
  ) -> Result {
    self
      .done(Command::Commit {
        message,
        push,
        thread,
      })
      .await
  }

  pub async fn configure(
    &self,
    thread: ThreadId,
    option: String,
    value: String,
  ) -> Result {
    self
      .done(Command::Configure {
        option,
        thread,
        value,
      })
      .await
  }

  pub async fn configure_settings(
    &self,
    project: Option<ProjectId>,
    settings: Vec<Setting>,
  ) -> Result {
    self
      .done(Command::ConfigureSettings { project, settings })
      .await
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
      let (mut websocket, _) = tokio_tungstenite::connect_async(request)
        .await
        .context(error::Connect { address })?;

      let hello = Self::read_hello(address, &mut websocket).await?;

      Ok::<_, Error>((websocket, hello))
    })
    .await
    .ok()
    .context(error::ConnectTimeout { address })??;

    let (sender, outgoing) = mpsc::unbounded_channel();

    let (notify, notifications) = mpsc::unbounded_channel();

    let pending = Arc::new(Mutex::new(Some(HashMap::new())));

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
  ) -> Result<AutomationId> {
    match self.execute(Command::CreateAutomation { spec }).await? {
      Response::AutomationCreated { automation } => Ok(automation),
      response => error::UnexpectedResponse { response }.fail(),
    }
  }

  pub async fn create_thread(
    &self,
    project: ProjectId,
    title: &str,
    base: Option<&str>,
  ) -> Result<ThreadId> {
    match self
      .execute(Command::CreateThread {
        base: base.map(str::to_owned),
        project,
        title: title.into(),
      })
      .await?
    {
      Response::ThreadCreated { thread } => Ok(thread),
      response => error::UnexpectedResponse { response }.fail(),
    }
  }

  pub async fn delete_automation(&self, automation: AutomationId) -> Result {
    self.done(Command::DeleteAutomation { automation }).await
  }

  pub async fn diff(
    &self,
    thread: ThreadId,
    options: DiffOptions,
  ) -> Result<Vec<FileDiff>> {
    match self.execute(Command::Diff { options, thread }).await? {
      Response::Diff { files } => Ok(files),
      response => error::UnexpectedResponse { response }.fail(),
    }
  }

  async fn done(&self, command: Command) -> Result {
    match self.execute(command).await? {
      Response::Done => Ok(()),
      response => error::UnexpectedResponse { response }.fail(),
    }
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
            ServerMessage::Tail { tail } => {
              notify.send(Notification::Tail(tail)).ok();
              continue;
            }
            ServerMessage::Update { update } => {
              notify.send(Notification::Update(update)).ok();
              continue;
            }
          };

          let sender = pending
            .lock()
            .unwrap()
            .as_mut()
            .and_then(|pending| pending.remove(&id));

          if let Some(sender) = sender {
            sender.send(result).ok();
          }
        }
      }
    }

    pending.lock().unwrap().take();
  }

  pub async fn end_session(&self, session: SessionId) -> Result {
    self.done(Command::EndSession { session }).await
  }

  pub async fn execute(&self, command: Command) -> Result<Response> {
    self
      .request(|id| ClientMessage::Command {
        command,
        id,
        request: Some(CommandId::generate()),
      })
      .await
  }

  pub async fn files(
    &self,
    project: ProjectId,
    thread: Option<ThreadId>,
  ) -> Result<Vec<String>> {
    match self.execute(Command::Files { project, thread }).await? {
      Response::Files { files } => Ok(files),
      response => error::UnexpectedResponse { response }.fail(),
    }
  }

  pub async fn harnesses(&self) -> Result<Vec<HarnessInfo>> {
    match self.execute(Command::Harnesses).await? {
      Response::Harnesses { harnesses } => Ok(harnesses),
      response => error::UnexpectedResponse { response }.fail(),
    }
  }

  #[must_use]
  pub fn hello(&self) -> &Hello {
    &self.hello
  }

  pub async fn open_project(&self, root: &Utf8Path) -> Result<ProjectId> {
    match self
      .execute(Command::OpenProject { root: root.into() })
      .await?
    {
      Response::ProjectOpened { project } => Ok(project),
      response => error::UnexpectedResponse { response }.fail(),
    }
  }

  pub async fn open_scratch(&self) -> Result<ProjectId> {
    match self.execute(Command::OpenScratch).await? {
      Response::ProjectOpened { project } => Ok(project),
      response => error::UnexpectedResponse { response }.fail(),
    }
  }

  pub async fn pause_automation(&self, automation: AutomationId) -> Result {
    self.done(Command::PauseAutomation { automation }).await
  }

  pub async fn pin_thread(&self, thread: ThreadId) -> Result {
    self.done(Command::PinThread { thread }).await
  }

  pub async fn probe(&self, harness: Option<HarnessName>) -> Result {
    self.done(Command::Probe { harness }).await
  }

  pub async fn prompt(&self, session: SessionId, text: &str) -> Result<RunId> {
    match self
      .execute(Command::Prompt {
        session,
        text: text.into(),
      })
      .await?
    {
      Response::RunStarted { run } => Ok(run),
      response => error::UnexpectedResponse { response }.fail(),
    }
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

  pub async fn rename_thread(&self, thread: ThreadId, title: String) -> Result {
    self.done(Command::RenameThread { thread, title }).await
  }

  async fn request(
    &self,
    message: impl FnOnce(u64) -> ClientMessage,
  ) -> Result<Response> {
    let id = self.next.fetch_add(1, Ordering::Relaxed);

    let (sender, receiver) = oneshot::channel();

    self
      .pending
      .lock()
      .unwrap()
      .as_mut()
      .context(error::ConnectionClosed)?
      .insert(id, sender);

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

  pub async fn resolve(
    &self,
    approval: ApprovalId,
    response: ApprovalResponse,
  ) -> Result {
    self.done(Command::Resolve { approval, response }).await
  }

  pub async fn resume(&self, thread: ThreadId) -> Result {
    self.done(Command::Resume { thread }).await
  }

  pub async fn resume_automation(&self, automation: AutomationId) -> Result {
    self.done(Command::ResumeAutomation { automation }).await
  }

  pub async fn rewind(&self, run: RunId, files: bool) -> Result {
    self.done(Command::Rewind { files, run }).await
  }

  pub async fn run_automation(
    &self,
    automation: AutomationId,
  ) -> Result<(ThreadId, RunId)> {
    match self.execute(Command::RunAutomation { automation }).await? {
      Response::AutomationTriggered { run, thread } => Ok((thread, run)),
      response => error::UnexpectedResponse { response }.fail(),
    }
  }

  pub async fn send(
    &self,
    thread: ThreadId,
    harness: Option<HarnessName>,
    text: &str,
    attachments: Vec<Attachment>,
    interrupt: bool,
  ) -> Result<RunId> {
    match self
      .execute(Command::Send {
        attachments,
        harness,
        interrupt,
        text: text.parse()?,
        thread,
      })
      .await?
    {
      Response::RunQueued { run } => Ok(run),
      response => error::UnexpectedResponse { response }.fail(),
    }
  }

  pub async fn shutdown(&self) -> Result {
    match self.request(|id| ClientMessage::Shutdown { id }).await? {
      Response::Done => Ok(()),
      response => error::UnexpectedResponse { response }.fail(),
    }
  }

  pub async fn sign_in(&self, harness: HarnessName, method: String) -> Result {
    self.done(Command::SignIn { harness, method }).await
  }

  pub async fn start_session(
    &self,
    thread: ThreadId,
    harness: Option<HarnessName>,
  ) -> Result<SessionId> {
    match self
      .execute(Command::StartSession { harness, thread })
      .await?
    {
      Response::SessionStarted { session } => Ok(session),
      response => error::UnexpectedResponse { response }.fail(),
    }
  }

  pub async fn stop(&self, run: RunId) -> Result {
    self.done(Command::Stop { run }).await
  }

  pub async fn subscribe(&self, after: Option<u64>) -> Result {
    match self
      .request(|id| ClientMessage::Subscribe { after, id })
      .await?
    {
      Response::Done => Ok(()),
      response => error::UnexpectedResponse { response }.fail(),
    }
  }

  pub async fn unpin_thread(&self, thread: ThreadId) -> Result {
    self.done(Command::UnpinThread { thread }).await
  }

  pub async fn update_automation(
    &self,
    automation: AutomationId,
    spec: AutomationSpec,
  ) -> Result {
    self
      .done(Command::UpdateAutomation { automation, spec })
      .await
  }

  pub async fn view_thread(&self, thread: ThreadId, run: RunId) -> Result {
    self.done(Command::ViewThread { run, thread }).await
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_protocol::{Event, Record},
    tokio::net::TcpListener,
    tungstenite::{Bytes, handshake::server, protocol::Role},
  };

  #[tokio::test]
  async fn client() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();

    let address = listener.local_addr().unwrap();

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
        let (stream, _) = listener.accept().await.unwrap();

        let mut websocket = tokio_tungstenite::accept_hdr_async(
          stream,
          |request: &server::Request, response: server::Response| {
            assert_eq!(request.headers()[header::AUTHORIZATION], "Bearer foo");
            Ok(response)
          },
        )
        .await
        .unwrap();

        let hello = ServerMessage::Hello(Hello {
          build: "foo".into(),
          pid: 0,
          version: "bar".into(),
        });

        websocket
          .send(Message::text(serde_json::to_string(&hello).unwrap()))
          .await
          .unwrap();

        let script = [
          (
            ClientMessage::Command {
              command: Command::CloseThread { thread },
              id: 0,
              request: None,
            },
            vec![ServerMessage::Error {
              id: 0,
              message: "bar".into(),
            }],
          ),
          (
            ClientMessage::Subscribe { after: None, id: 1 },
            vec![
              ServerMessage::Event(record),
              ServerMessage::Response {
                id: 1,
                response: Response::Done,
              },
            ],
          ),
        ];

        for (expected, replies) in script {
          let Message::Text(text) = websocket.next().await.unwrap().unwrap()
          else {
            panic!("expected text message");
          };

          let message = match serde_json::from_str(&text).unwrap() {
            ClientMessage::Command {
              command,
              id,
              request,
            } => {
              assert!(request.is_some());
              ClientMessage::Command {
                command,
                id,
                request: None,
              }
            }
            message @ (ClientMessage::Shutdown { .. }
            | ClientMessage::Subscribe { .. }) => message,
          };

          assert_eq!(message, expected);

          for reply in replies {
            websocket
              .send(Message::text(serde_json::to_string(&reply).unwrap()))
              .await
              .unwrap();
          }
        }

        websocket.close(None).await.unwrap();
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
      client.close_thread(thread).await.unwrap_err().to_string(),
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
      client.close_thread(thread).await.unwrap_err().to_string(),
      "connection closed",
    );
  }

  #[tokio::test(start_paused = true)]
  async fn connect_timeout() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();

    let address = listener.local_addr().unwrap();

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
}
