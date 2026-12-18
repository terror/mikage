use super::*;

#[derive(Clone)]
pub struct Daemon(Arc<Inner>);

struct Inner {
  data: Utf8PathBuf,
  events: broadcast::Sender<Record>,
  harnesses: Vec<Harness>,
  live: Mutex<HashMap<SessionId, Live>>,
  permissions: Mutex<HashMap<ApprovalId, Permission>>,
  state: watch::Sender<State>,
  store: Mutex<Store>,
  updates: broadcast::Sender<Update>,
}

impl Daemon {
  const DATABASE: &str = "mikage.db";

  const EVENT_CAPACITY: usize = 1024;

  const LOGS: &str = "logs";

  const UPDATE_CAPACITY: usize = 1024;

  const WORKTREES: &str = "worktrees";

  fn append(&self, event: Event) -> Result {
    let mut store = self.0.store.lock().unwrap();

    let record = store.append(event)?;

    self.0.state.send_replace(store.state().clone());

    self.0.events.send(record).ok();

    Ok(())
  }

  pub async fn close_thread(&self, id: ThreadId) -> Result {
    let thread = self.thread(id)?;

    self.append(Event::ThreadClosed { id })?;

    Repository::discover(&thread.repository)
      .await?
      .remove_worktree(&thread.worktree)
      .await?;

    Ok(())
  }

  pub async fn create_thread(
    &self,
    repository: &Utf8Path,
    title: &str,
  ) -> Result<ThreadId> {
    let repository = Repository::discover(repository).await?;

    let id = ThreadId::generate();

    let worktree = repository
      .add_worktree(
        &self.0.data.join(Self::WORKTREES).join(id.to_string()),
        &format!("mikage/{id}"),
      )
      .await?;

    self.append(Event::ThreadCreated {
      id,
      repository: repository.root().into(),
      title: title.into(),
      worktree: worktree.path,
    })?;

    Ok(id)
  }

  pub async fn end_session(&self, id: SessionId) -> Result {
    let live = self
      .0
      .live
      .lock()
      .unwrap()
      .remove(&id)
      .context(error::SessionNotLive { id })?;

    live.stop.send(()).ok();

    live.supervisor.await.ok();

    self.append(Event::SessionEnded { id })
  }

  pub fn open(data: &Utf8Path, harnesses: Vec<Harness>) -> Result<Self> {
    let logs = data.join(Self::LOGS);

    std::fs::create_dir_all(&logs)
      .context(error::DataDirectory { path: &logs })?;

    let store = Store::open(&data.join(Self::DATABASE))?;

    let (state, _) = watch::channel(store.state().clone());

    Ok(Self(Arc::new(Inner {
      data: data.into(),
      events: broadcast::channel(Self::EVENT_CAPACITY).0,
      harnesses,
      live: Mutex::default(),
      permissions: Mutex::default(),
      state,
      store: Mutex::new(store),
      updates: broadcast::channel(Self::UPDATE_CAPACITY).0,
    })))
  }

  pub async fn prompt(&self, id: SessionId, text: &str) -> Result<StopReason> {
    let (client, session) = {
      let live = self.0.live.lock().unwrap();

      let live = live.get(&id).context(error::SessionNotLive { id })?;

      (live.client.clone(), live.session.clone())
    };

    let response = client
      .request(v1::PromptRequest::new(
        session,
        vec![v1::ContentBlock::Text(v1::TextContent::new(text))],
      ))
      .await?;

    Ok(response.stop_reason.normalize())
  }

  async fn request_approval(&self, session: SessionId, permission: Permission) {
    let id = ApprovalId::generate();

    let title = permission
      .request
      .tool_call
      .fields
      .title
      .clone()
      .unwrap_or_default();

    let options = permission
      .request
      .options
      .iter()
      .cloned()
      .map(Normalize::normalize)
      .collect();

    self.0.permissions.lock().unwrap().insert(id, permission);

    if self
      .append(Event::ApprovalRequested {
        id,
        options,
        session,
        title,
      })
      .is_err()
    {
      let permission = self.0.permissions.lock().unwrap().remove(&id);

      if let Some(permission) = permission {
        permission
          .respond(v1::RequestPermissionOutcome::Cancelled)
          .await
          .ok();
      }
    }
  }

  pub async fn resolve(
    &self,
    id: ApprovalId,
    response: ApprovalResponse,
  ) -> Result {
    self.append(Event::ApprovalResolved {
      id,
      response: response.clone(),
    })?;

    let permission = self
      .0
      .permissions
      .lock()
      .unwrap()
      .remove(&id)
      .context(error::ApprovalNotLive { id })?;

    let outcome = match response {
      ApprovalResponse::Declined => v1::RequestPermissionOutcome::Cancelled,
      ApprovalResponse::Selected { option } => {
        v1::RequestPermissionOutcome::Selected(
          v1::SelectedPermissionOutcome::new(option),
        )
      }
    };

    permission.respond(outcome).await?;

    Ok(())
  }

  pub async fn start_session(
    &self,
    thread: ThreadId,
    harness: &HarnessName,
  ) -> Result<SessionId> {
    let worktree = self.thread(thread)?.worktree;

    let harness = self
      .0
      .harnesses
      .iter()
      .find(|candidate| candidate.name == *harness)
      .context(error::HarnessNotFound {
        name: harness.clone(),
      })?;

    let id = SessionId::generate();

    let log = self.0.data.join(Self::LOGS).join(format!("{id}.log"));

    let connection = harness
      .connect(File::create(&log).context(error::LogCreate { path: log })?)
      .await?;

    let response = connection
      .agent
      .client
      .request(v1::NewSessionRequest::new(worktree))
      .await?;

    self.append(Event::SessionStarted {
      harness: harness.name.clone(),
      id,
      thread,
    })?;

    let client = connection.agent.client.clone();

    let (stop, stopped) = oneshot::channel();

    let supervisor =
      tokio::spawn(self.clone().supervise(id, connection.agent, stopped));

    self.0.live.lock().unwrap().insert(
      id,
      Live {
        client,
        session: response.session_id,
        stop,
        supervisor,
      },
    );

    Ok(id)
  }

  pub fn state(&self) -> watch::Receiver<State> {
    self.0.state.subscribe()
  }

  pub fn subscribe(
    &self,
    after: u64,
  ) -> Result<(Vec<Record>, broadcast::Receiver<Record>)> {
    let store = self.0.store.lock().unwrap();

    let events = self.0.events.subscribe();

    Ok((store.records(after)?, events))
  }

  async fn supervise(
    self,
    session: SessionId,
    mut agent: Agent,
    mut stop: oneshot::Receiver<()>,
  ) {
    loop {
      tokio::select! {
        _ = &mut stop => break,
        incoming = agent.inbox.recv() => match incoming {
          Some(Incoming::Permission(permission)) => {
            self.request_approval(session, permission).await;
          }
          Some(Incoming::Update(notification)) => {
            if let Some(event) = notification.update.normalize() {
              self.0.updates.send(Update { event, session }).ok();
            }
          }
          None => break,
        },
      }
    }

    agent.kill().await.ok();
  }

  fn thread(&self, id: ThreadId) -> Result<Thread> {
    self
      .0
      .state
      .borrow()
      .threads()
      .get(&id)
      .cloned()
      .context(error::ThreadNotFound { id })
  }

  pub fn updates(&self) -> broadcast::Receiver<Update> {
    self.0.updates.subscribe()
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_protocol::{
      AgentEvent, Approval, ApprovalOption, ApprovalOptionKind, SessionState,
      ThreadState,
    },
    std::process::Command,
    tempfile::TempDir,
  };

  struct Fixture {
    _dir: TempDir,
    daemon: Daemon,
    repository: Utf8PathBuf,
  }

  impl Fixture {
    fn new() -> Self {
      let dir = TempDir::new().unwrap();

      let root =
        Utf8PathBuf::try_from(dir.path().canonicalize().unwrap()).unwrap();

      let repository = root.join("repository");

      std::fs::create_dir(&repository).unwrap();

      for args in [
        &["init", "-q"][..],
        &[
          "-c",
          "user.name=foo",
          "-c",
          "user.email=foo@bar",
          "-c",
          "commit.gpgsign=false",
          "commit",
          "-q",
          "--allow-empty",
          "-m",
          "foo",
        ],
      ] {
        assert!(
          Command::new("git")
            .arg("-C")
            .arg(&repository)
            .args(args)
            .status()
            .unwrap()
            .success()
        );
      }

      let script = r#"
        echo foo >&2
        read line
        echo '{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":1}}'
        read line
        echo '{"jsonrpc":"2.0","id":1,"result":{"sessionId":"foo"}}'
        read line
        echo '{"jsonrpc":"2.0","method":"session/update","params":{"sessionId":"foo","update":{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"hello"}}}}'
        echo '{"jsonrpc":"2.0","id":"bar","method":"session/request_permission","params":{"sessionId":"foo","toolCall":{"toolCallId":"baz","title":"qux"},"options":[{"optionId":"allow","name":"Allow","kind":"allow_once"}]}}'
        read line
        case "$line" in
          *'"optionId":"allow"'*) reason=end_turn ;;
          *) reason=refusal ;;
        esac
        echo "{\"jsonrpc\":\"2.0\",\"id\":2,\"result\":{\"stopReason\":\"$reason\"}}"
        cat
      "#;

      let daemon = Daemon::open(
        &root.join("data"),
        vec![Harness {
          args: vec!["-c".into(), script.into()],
          name: "foo".parse().unwrap(),
          program: "sh".into(),
        }],
      )
      .unwrap();

      Self {
        _dir: dir,
        daemon,
        repository,
      }
    }
  }

  #[tokio::test]
  async fn errors() {
    let fixture = Fixture::new();

    let daemon = &fixture.daemon;

    let repository = &fixture.repository;

    let session = SessionId::generate();

    assert_eq!(
      daemon.prompt(session, "foo").await.unwrap_err().to_string(),
      format!("session `{session}` is not live"),
    );

    let thread = ThreadId::generate();

    assert_eq!(
      daemon
        .start_session(thread, &"foo".parse().unwrap())
        .await
        .unwrap_err()
        .to_string(),
      format!("thread `{thread}` not found"),
    );

    let thread = daemon.create_thread(repository, "foo").await.unwrap();

    assert_eq!(
      daemon
        .start_session(thread, &"bar".parse().unwrap())
        .await
        .unwrap_err()
        .to_string(),
      "harness `bar` not found",
    );
  }

  #[tokio::test]
  async fn subscribe() {
    let fixture = Fixture::new();

    let daemon = &fixture.daemon;

    let thread = daemon
      .create_thread(&fixture.repository, "foo")
      .await
      .unwrap();

    let (records, mut events) = daemon.subscribe(0).unwrap();

    assert_eq!(
      records
        .iter()
        .map(|record| record.sequence)
        .collect::<Vec<u64>>(),
      [1],
    );

    assert_eq!(daemon.subscribe(1).unwrap().0, []);

    daemon.close_thread(thread).await.unwrap();

    assert_eq!(
      events.recv().await.unwrap(),
      Record {
        event: Event::ThreadClosed { id: thread },
        sequence: 2,
      },
    );
  }

  #[tokio::test]
  async fn session() {
    let fixture = Fixture::new();

    let daemon = &fixture.daemon;

    let repository = &fixture.repository;

    let thread = daemon.create_thread(repository, "foo").await.unwrap();

    let worktree = daemon.state().borrow().threads()[&thread].worktree.clone();

    assert_eq!(
      worktree,
      daemon.0.data.join("worktrees").join(thread.to_string()),
    );

    assert!(worktree.join(".git").exists());

    let session = daemon
      .start_session(thread, &"foo".parse().unwrap())
      .await
      .unwrap();

    let mut updates = daemon.updates();

    let prompt = tokio::spawn({
      let daemon = daemon.clone();
      async move { daemon.prompt(session, "bar").await }
    });

    let approval = *daemon
      .state()
      .wait_for(|state| state.pending_approvals().count() > 0)
      .await
      .unwrap()
      .pending_approvals()
      .next()
      .unwrap()
      .0;

    daemon
      .resolve(
        approval,
        ApprovalResponse::Selected {
          option: "allow".into(),
        },
      )
      .await
      .unwrap();

    assert_eq!(
      updates.recv().await.unwrap(),
      Update {
        event: AgentEvent::MessageChunk {
          text: "hello".into(),
        },
        session,
      },
    );

    assert_eq!(prompt.await.unwrap().unwrap(), StopReason::EndTurn);

    daemon.end_session(session).await.unwrap();

    assert_eq!(
      std::fs::read_to_string(
        daemon.0.data.join("logs").join(format!("{session}.log"))
      )
      .unwrap(),
      "foo\n",
    );

    daemon.close_thread(thread).await.unwrap();

    assert!(!worktree.exists());

    let state = daemon.state().borrow().clone();

    assert_eq!(
      state.approvals()[&approval],
      Approval {
        options: vec![ApprovalOption {
          id: "allow".into(),
          kind: ApprovalOptionKind::AllowOnce,
          name: "Allow".into(),
        }],
        response: Some(ApprovalResponse::Selected {
          option: "allow".into(),
        }),
        session,
        title: "qux".into(),
      },
    );

    assert_eq!(state.sessions()[&session].state, SessionState::Ended);

    assert_eq!(state.threads()[&thread].state, ThreadState::Closed);
  }
}
