use super::*;

#[derive(Clone)]
pub struct Client {
  hello: Hello,
  next: Arc<AtomicU64>,
  pending: Pending,
  sender: mpsc::UnboundedSender<ClientMessage>,
}

impl Client {
  pub async fn archive_thread(&self, thread: ThreadId) -> Result {
    self.done(Command::ArchiveThread { thread }).await
  }

  pub async fn branches(
    &self,
    project: ProjectId,
  ) -> Result<(Vec<String>, Option<String>)> {
    self
      .call(
        Command::Branches { project },
        pick!(Response::Branches { branches, current } => (branches, current)),
      )
      .await
  }

  async fn call<T>(
    &self,
    command: Command,
    pick: impl FnOnce(Response) -> Result<T, Response>,
  ) -> Result<T> {
    self
      .request(
        |id| ClientMessage::Command {
          command,
          id,
          request: Some(CommandId::generate()),
        },
        pick,
      )
      .await
  }

  pub async fn cancel(&self, run: RunId) -> Result {
    self.done(Command::Cancel { run }).await
  }

  pub async fn cleanup(&self) -> Result<CleanupId> {
    self
      .call(
        Command::Cleanup,
        pick!(Response::CleanupStarted { cleanup } => cleanup),
      )
      .await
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

  pub async fn configure_settings(&self, changes: Vec<Change>) -> Result {
    self.done(Command::ConfigureSettings { changes }).await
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
      let (mut websocket, _) =
        match tokio_tungstenite::connect_async(request).await {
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
    self
      .call(
        Command::CreateAutomation { spec, thread },
        pick!(Response::AutomationCreated { automation } => automation),
      )
      .await
  }

  pub async fn create_thread(
    &self,
    project: ProjectId,
    title: &str,
    base: Option<&str>,
  ) -> Result<ThreadId> {
    self
      .call(
        Command::CreateThread {
          base: base.map(str::to_owned),
          project,
          title: title.into(),
        },
        pick!(Response::ThreadCreated { thread } => thread),
      )
      .await
  }

  pub async fn delete_automation(&self, automation: AutomationId) -> Result {
    self.done(Command::DeleteAutomation { automation }).await
  }

  pub async fn delete_thread(&self, thread: ThreadId) -> Result {
    self.done(Command::DeleteThread { thread }).await
  }

  pub async fn diff(
    &self,
    thread: ThreadId,
    options: DiffOptions,
  ) -> Result<Vec<FileDiff>> {
    self
      .call(
        Command::Diff { options, thread },
        pick!(Response::Diff { files } => files),
      )
      .await
  }

  async fn done(&self, command: Command) -> Result {
    self.call(command, pick!(Response::Done => ())).await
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

          pending.complete(id, result);
        }
      }
    }

    pending.close();
  }

  pub async fn end_session(&self, session: SessionId) -> Result {
    self.done(Command::EndSession { session }).await
  }

  pub async fn execute(&self, command: Command) -> Result<Response> {
    self.call(command, Ok).await
  }

  pub async fn files(
    &self,
    project: ProjectId,
    thread: Option<ThreadId>,
  ) -> Result<Vec<String>> {
    self
      .call(
        Command::Files { project, thread },
        pick!(Response::Files { files } => files),
      )
      .await
  }

  pub async fn fork_thread(
    &self,
    thread: ThreadId,
    run: Option<RunId>,
  ) -> Result<ThreadId> {
    self
      .call(
        Command::ForkThread { run, thread },
        pick!(Response::ThreadCreated { thread } => thread),
      )
      .await
  }

  pub async fn harnesses(&self) -> Result<Vec<HarnessInfo>> {
    self
      .call(
        Command::Harnesses,
        pick!(Response::Harnesses { harnesses } => harnesses),
      )
      .await
  }

  #[must_use]
  pub fn hello(&self) -> &Hello {
    &self.hello
  }

  pub async fn open_automation(
    &self,
    automation: AutomationId,
  ) -> Result<ThreadId> {
    self
      .call(
        Command::OpenAutomation { automation },
        pick!(Response::AutomationOpened { thread } => thread),
      )
      .await
  }

  pub async fn open_project(&self, root: &Utf8Path) -> Result<ProjectId> {
    self
      .call(
        Command::OpenProject { root: root.into() },
        pick!(Response::ProjectOpened { project } => project),
      )
      .await
  }

  pub async fn open_pull_request(
    &self,
    thread: ThreadId,
    message: Option<String>,
  ) -> Result {
    self
      .done(Command::OpenPullRequest { message, thread })
      .await
  }

  pub async fn open_scratch(&self) -> Result<ProjectId> {
    self
      .call(
        Command::OpenScratch,
        pick!(Response::ProjectOpened { project } => project),
      )
      .await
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
    self
      .call(
        Command::Prompt {
          session,
          text: text.into(),
        },
        pick!(Response::RunStarted { run } => run),
      )
      .await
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

  pub async fn remove_project(
    &self,
    project: ProjectId,
    force: bool,
  ) -> Result {
    self.done(Command::RemoveProject { force, project }).await
  }

  pub async fn rename_thread(&self, thread: ThreadId, title: String) -> Result {
    self.done(Command::RenameThread { thread, title }).await
  }

  pub async fn reopen_thread(&self, thread: ThreadId) -> Result {
    self.done(Command::ReopenThread { thread }).await
  }

  async fn request<T>(
    &self,
    message: impl FnOnce(u64) -> ClientMessage,
    pick: impl FnOnce(Response) -> Result<T, Response>,
  ) -> Result<T> {
    let id = self.next.fetch_add(1, Ordering::Relaxed);

    let receiver = self.pending.insert(id)?;

    self
      .sender
      .send(message(id))
      .ok()
      .context(error::ConnectionClosed)?;

    let response = receiver
      .await
      .ok()
      .context(error::ConnectionClosed)?
      .map_err(|message| error::Remote { message }.build())?;

    pick(response)
      .map_err(|response| error::UnexpectedResponse { response }.build())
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
    self
      .call(
        Command::RunAutomation { automation },
        pick!(Response::AutomationTriggered { run, thread } => (thread, run)),
      )
      .await
  }

  pub async fn send(
    &self,
    thread: ThreadId,
    harness: Option<HarnessName>,
    text: &str,
    attachments: Vec<Attachment>,
    interrupt: bool,
  ) -> Result<RunId> {
    self
      .call(
        Command::Send {
          attachments,
          harness,
          interrupt,
          text: text.parse()?,
          thread,
        },
        pick!(Response::RunQueued { run } => run),
      )
      .await
  }

  pub async fn shutdown(&self) -> Result {
    self
      .request(
        |id| ClientMessage::Shutdown { id },
        pick!(Response::Done => ()),
      )
      .await
  }

  pub async fn sign_in(&self, harness: HarnessName, method: String) -> Result {
    self.done(Command::SignIn { harness, method }).await
  }

  pub async fn snooze_thread(
    &self,
    thread: ThreadId,
    until: Timestamp,
  ) -> Result {
    self.done(Command::SnoozeThread { thread, until }).await
  }

  pub async fn start_session(
    &self,
    thread: ThreadId,
    harness: Option<HarnessName>,
  ) -> Result<SessionId> {
    self
      .call(
        Command::StartSession { harness, thread },
        pick!(Response::SessionStarted { session } => session),
      )
      .await
  }

  pub async fn stop(&self, run: RunId) -> Result {
    self.done(Command::Stop { run }).await
  }

  pub async fn subscribe(&self, after: Option<u64>) -> Result {
    self
      .request(
        |id| ClientMessage::Subscribe { after, id },
        pick!(Response::Done => ()),
      )
      .await
  }

  pub async fn unarchive_thread(&self, thread: ThreadId) -> Result {
    self.done(Command::UnarchiveThread { thread }).await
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

  pub async fn wake_thread(&self, thread: ThreadId) -> Result {
    self.done(Command::WakeThread { thread }).await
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
            request: None,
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
