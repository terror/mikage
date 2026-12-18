use super::*;

#[derive(Clone)]
pub struct Orchestrator(Arc<Inner>);

struct Inner {
  data: Utf8PathBuf,
  events: broadcast::Sender<Record>,
  harnesses: Vec<Harness>,
  live: Mutex<HashMap<SessionId, Live>>,
  notify: Notify,
  permissions: Mutex<HashMap<ApprovalId, Permission>>,
  state: watch::Sender<State>,
  store: Mutex<Store>,
  updates: broadcast::Sender<Update>,
}

impl Orchestrator {
  const ATTEMPTS: u32 = 5;

  const DATABASE: &str = "mikage.db";

  const EVENT_CAPACITY: usize = 1024;

  const LOGS: &str = "logs";

  const POLL: Duration = Duration::from_secs(1);

  const UPDATE_CAPACITY: usize = 1024;

  const WORKTREES: &str = "worktrees";

  fn append(&self, event: Event) -> Result {
    self.commit(Commit {
      events: vec![event],
      ..Commit::default()
    })
  }

  pub async fn cancel(&self, id: RunId) -> Result {
    let (session, approvals) = {
      let state = self.0.state.borrow();

      let run = state.runs().get(&id).context(error::RunNotFound { id })?;

      ensure! {
        run.state == RunState::Running,
        error::RunNotRunning { id },
      }

      let approvals = state
        .pending_approvals()
        .filter(|(_, approval)| approval.session == run.session)
        .map(|(approval, _)| *approval)
        .collect::<Vec<ApprovalId>>();

      (run.session, approvals)
    };

    self
      .0
      .live
      .lock()
      .unwrap()
      .get(&session)
      .context(error::SessionNotLive { id: session })?
      .cancels
      .send(id)
      .ok();

    for approval in approvals {
      self.resolve(approval, ApprovalResponse::Declined).await?;
    }

    Ok(())
  }

  pub fn close_thread(&self, command: CommandId, id: ThreadId) -> Result {
    self.thread(id)?;

    self.commit(Commit {
      enqueue: vec![Self::enqueue(
        command,
        &Effect::RemoveWorktree { thread: id },
      )],
      events: vec![Event::ThreadClosed { id }],
      ..Commit::default()
    })
  }

  fn commit(&self, commit: Commit) -> Result {
    let enqueued = !commit.enqueue.is_empty();

    let mut store = self.0.store.lock().unwrap();

    let records = store.commit(Timestamp::now(), commit)?;

    self.0.state.send_replace(store.state().clone());

    for record in records {
      self.0.events.send(record).ok();
    }

    if enqueued {
      self.0.notify.notify_one();
    }

    Ok(())
  }

  pub fn create_thread(
    &self,
    command: CommandId,
    project: ProjectId,
    title: &str,
  ) -> Result<ThreadId> {
    self.project(project)?;

    let id = ThreadId::generate();

    self.commit(Commit {
      enqueue: vec![Self::enqueue(
        command,
        &Effect::AddWorktree { thread: id },
      )],
      events: vec![Event::ThreadCreated {
        id,
        pending: true,
        project,
        title: title.into(),
        worktree: self.0.data.join(Self::WORKTREES).join(id.to_string()),
      }],
      receipt: Some(Receipt {
        command,
        response: serde_json::to_string(&Response::ThreadCreated {
          thread: id,
        })
        .unwrap(),
      }),
      ..Commit::default()
    })?;

    Ok(id)
  }

  async fn dispatch(
    &self,
    command: CommandId,
    request: Command,
  ) -> Result<Response> {
    match request {
      Command::Cancel { run } => {
        self.cancel(run).await?;
        Ok(Response::Done)
      }
      Command::CloseThread { thread } => {
        self.close_thread(command, thread)?;
        Ok(Response::Done)
      }
      Command::CreateThread { project, title } => Ok(Response::ThreadCreated {
        thread: self.create_thread(command, project, &title)?,
      }),
      Command::EndSession { session } => {
        self.end_session(session).await?;
        Ok(Response::Done)
      }
      Command::Harnesses => Ok(Response::Harnesses {
        harnesses: self
          .0
          .harnesses
          .iter()
          .map(|harness| harness.name.clone())
          .collect(),
      }),
      Command::OpenProject { root } => Ok(Response::ProjectOpened {
        project: self.open_project(&root).await?,
      }),
      Command::Prompt { session, text } => Ok(Response::RunStarted {
        run: self.prompt(session, &text)?,
      }),
      Command::Resolve { approval, response } => {
        self.resolve(approval, response).await?;
        Ok(Response::Done)
      }
      Command::StartSession { harness, thread } => {
        Ok(Response::SessionStarted {
          session: self.start_session(thread, &harness).await?,
        })
      }
    }
  }

  async fn effect(&self, effect: &Effect) -> Result<Vec<Event>> {
    let id = effect.thread();

    let thread = self.thread(id)?;

    let root = self.project(thread.project)?.root;

    match effect {
      Effect::AddWorktree { .. } => {
        if !thread.worktree.exists() {
          Repository::discover(&root)
            .await?
            .add_worktree(&thread.worktree, &format!("mikage/{id}"))
            .await?;
        }

        Ok(vec![Event::WorktreeAdded { thread: id }])
      }
      Effect::RemoveWorktree { .. } => {
        if thread.worktree.exists() {
          Repository::discover(&root)
            .await?
            .remove_worktree(&thread.worktree)
            .await?;
        }

        Ok(Vec::new())
      }
    }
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

  fn enqueue(command: CommandId, effect: &Effect) -> Enqueue {
    Enqueue {
      command,
      effect: serde_json::to_string(effect).unwrap(),
      thread: Some(effect.thread()),
    }
  }

  pub async fn execute(
    &self,
    request: Option<CommandId>,
    command: Command,
  ) -> Result<Response> {
    if let Some(request) = request {
      let receipt = self.0.store.lock().unwrap().receipt(request)?;

      if let Some(response) = receipt {
        return serde_json::from_str(&response)
          .context(error::ReceiptDeserialize);
      }
    }

    let id = request.unwrap_or_else(CommandId::generate);

    let response = self.dispatch(id, command).await?;

    if request.is_some() {
      self.commit(Commit {
        receipt: Some(Receipt {
          command: id,
          response: serde_json::to_string(&response).unwrap(),
        }),
        ..Commit::default()
      })?;
    }

    Ok(response)
  }

  pub fn open(data: &Utf8Path, harnesses: Vec<Harness>) -> Result<Self> {
    let logs = data.join(Self::LOGS);

    std::fs::create_dir_all(&logs)
      .context(error::DataDirectory { path: &logs })?;

    let mut store = Store::open(&data.join(Self::DATABASE))?;

    Self::recover(&mut store)?;

    let (state, _) = watch::channel(store.state().clone());

    let orchestrator = Self(Arc::new(Inner {
      data: data.into(),
      events: broadcast::channel(Self::EVENT_CAPACITY).0,
      harnesses,
      live: Mutex::default(),
      notify: Notify::new(),
      permissions: Mutex::default(),
      state,
      store: Mutex::new(store),
      updates: broadcast::channel(Self::UPDATE_CAPACITY).0,
    }));

    tokio::spawn(orchestrator.clone().work());

    Ok(orchestrator)
  }

  pub async fn open_project(&self, root: &Utf8Path) -> Result<ProjectId> {
    let repository = Repository::discover(root).await?;

    let root = repository.root();

    let existing = self
      .0
      .state
      .borrow()
      .projects()
      .iter()
      .find(|(_, project)| project.root == root)
      .map(|(id, _)| *id);

    if let Some(id) = existing {
      return Ok(id);
    }

    let id = ProjectId::generate();

    self.append(Event::ProjectCreated {
      id,
      name: root.file_name().unwrap_or(root.as_str()).into(),
      root: root.into(),
    })?;

    Ok(id)
  }

  async fn perform(&self, claim: Claim) {
    let effect = serde_json::from_str::<Effect>(&claim.effect);

    let outcome = match &effect {
      Ok(effect) => {
        self.effect(effect).await.map_err(|error| error.to_string())
      }
      Err(error) => Err(error.to_string()),
    };

    let result = match outcome {
      Ok(events) => self.commit(Commit {
        events,
        settle: Some(Settle::Done { id: claim.id }),
        ..Commit::default()
      }),
      Err(error) if claim.attempts + 1 < Self::ATTEMPTS => {
        let delay = Duration::from_millis(100 << claim.attempts)
          .min(Duration::from_secs(30));

        let available = Timestamp::from(
          i64::from(Timestamp::now())
            + i64::try_from(delay.as_millis()).unwrap_or_default(),
        );

        self
          .0
          .store
          .lock()
          .unwrap()
          .retry(&claim.id, &error, available)
          .map_err(Error::from)
      }
      Err(error) => self.commit(Commit {
        events: effect
          .map_or_else(|_| Vec::new(), |effect| effect.failed(&error)),
        settle: Some(Settle::Failed {
          error,
          id: claim.id,
        }),
        ..Commit::default()
      }),
    };

    if let Err(error) = result {
      eprintln!("error: failed to settle effect: {error}");
    }
  }

  fn project(&self, id: ProjectId) -> Result<Project> {
    self
      .0
      .state
      .borrow()
      .projects()
      .get(&id)
      .cloned()
      .context(error::ProjectNotFound { id })
  }

  pub fn prompt(&self, session: SessionId, text: &str) -> Result<RunId> {
    let live = self.0.live.lock().unwrap();

    let live = live
      .get(&session)
      .context(error::SessionNotLive { id: session })?;

    let run = RunId::generate();

    self.append(Event::RunStarted {
      id: run,
      prompt: text.into(),
      session,
    })?;

    let prompt = Prompt {
      run,
      text: text.into(),
    };

    if live.prompts.send(prompt).is_err() {
      self.append(Event::RunFailed {
        id: run,
        message: "session supervisor exited".into(),
        transcript: Transcript::default(),
      })?;
    }

    Ok(run)
  }

  fn recover(store: &mut Store) -> Result {
    let state = store.state();

    let runs = state
      .runs()
      .iter()
      .filter(|(_, run)| run.state == RunState::Running)
      .map(|(id, run)| Event::RunFailed {
        id: *id,
        message: "server restarted".into(),
        transcript: run.transcript.clone(),
      });

    let approvals =
      state
        .pending_approvals()
        .map(|(id, _)| Event::ApprovalResolved {
          id: *id,
          response: ApprovalResponse::Declined,
        });

    let sessions = state
      .sessions()
      .iter()
      .filter(|(_, session)| session.state == SessionState::Running)
      .map(|(id, _)| Event::SessionEnded { id: *id });

    let events = runs
      .chain(approvals)
      .chain(sessions)
      .collect::<Vec<Event>>();

    for event in events {
      store.append(Timestamp::now(), event)?;
    }

    Ok(())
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
    self
      .0
      .state
      .subscribe()
      .wait_for(|state| {
        state
          .threads()
          .get(&thread)
          .is_none_or(|thread| thread.worktree_state != WorktreeState::Adding)
      })
      .await
      .ok();

    let Thread {
      worktree,
      worktree_state,
      ..
    } = self.thread(thread)?;

    if let WorktreeState::Failed { message } = worktree_state {
      return error::WorktreeFailed {
        id: thread,
        message,
      }
      .fail();
    }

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

    let (cancels, cancelled) = mpsc::unbounded_channel();

    let (prompts, prompted) = mpsc::unbounded_channel();

    let (stop, stopped) = oneshot::channel();

    let supervisor = tokio::spawn(self.clone().supervise(
      id,
      connection.agent,
      response.session_id,
      Channels {
        cancels: cancelled,
        prompts: prompted,
        stop: stopped,
      },
    ));

    self.0.live.lock().unwrap().insert(
      id,
      Live {
        cancels,
        prompts,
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
    acp: v1::SessionId,
    mut channels: Channels,
  ) {
    let mut pending = None::<(RunId, PromptFuture)>;

    let mut transcript = Transcript::default();

    loop {
      tokio::select! {
        biased;
        incoming = agent.inbox.recv() => match incoming {
          Some(Incoming::Permission(permission)) => {
            self.request_approval(session, permission).await;
          }
          Some(Incoming::Update(notification)) => {
            if let Some(event) = notification.update.normalize() {
              transcript.push(event.clone());

              self.0.updates.send(Update { event, session }).ok();
            }
          }
          None => break,
        },
        result = async { pending.as_mut().unwrap().1.as_mut().await },
          if pending.is_some() =>
        {
          let (run, _) = pending.take().unwrap();

          let transcript = std::mem::take(&mut transcript);

          let event = match result {
            Ok(result) => Event::RunCompleted {
              id: run,
              stop_reason: result.stop_reason.normalize(),
              transcript,
            },
            Err(error) => Event::RunFailed {
              id: run,
              message: error.to_string(),
              transcript,
            },
          };

          self.append(event).ok();
        }
        prompt = channels.prompts.recv(), if pending.is_none() => {
          let Some(Prompt { run, text }) = prompt else {
            break;
          };

          let client = agent.client.clone();

          let request = v1::PromptRequest::new(
            acp.clone(),
            vec![v1::ContentBlock::Text(v1::TextContent::new(text))],
          );

          transcript = Transcript::default();

          pending = Some((
            run,
            Box::pin(async move { client.request(request).await }),
          ));
        }
        Some(run) = channels.cancels.recv() => {
          if pending.as_ref().is_some_and(|(current, _)| *current == run) {
            let client = agent.client.clone();

            let notification = v1::CancelNotification::new(acp.clone());

            tokio::spawn(async move { client.notify(notification).await });
          }
        }
        _ = &mut channels.stop => break,
      }
    }

    if let Some((run, _)) = pending {
      self
        .append(Event::RunFailed {
          id: run,
          message: "session ended".into(),
          transcript,
        })
        .ok();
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
  async fn work(self) {
    loop {
      let claim = self.0.store.lock().unwrap().claim(Timestamp::now());

      match claim {
        Ok(Some(claim)) => self.perform(claim).await,
        Ok(None) => {
          tokio::time::timeout(Self::POLL, self.0.notify.notified())
            .await
            .ok();
        }
        Err(error) => {
          eprintln!("error: failed to claim effect: {error}");
          tokio::time::sleep(Self::POLL).await;
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_protocol::{
      AgentEvent, Approval, ApprovalOption, ApprovalOptionKind, Item, Run,
      StopReason, ThreadState,
    },
    tempfile::TempDir,
  };

  #[tokio::test]
  async fn cancel() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
      )
      .unwrap();

    let session = orchestrator
      .start_session(thread, &"bar".parse().unwrap())
      .await
      .unwrap();

    let run = orchestrator.prompt(session, "foo").unwrap();

    orchestrator.cancel(run).await.unwrap();

    let state = orchestrator
      .state()
      .wait_for(|state| state.runs()[&run].state != RunState::Running)
      .await
      .unwrap()
      .clone();

    assert_eq!(
      state.runs()[&run].state,
      RunState::Completed {
        stop_reason: StopReason::Cancelled,
      },
    );

    assert_eq!(
      orchestrator.cancel(run).await.unwrap_err().to_string(),
      format!("run `{run}` is not running"),
    );

    let missing = RunId::generate();

    assert_eq!(
      orchestrator.cancel(missing).await.unwrap_err().to_string(),
      format!("run `{missing}` not found"),
    );

    orchestrator.end_session(session).await.unwrap();
  }

  #[tokio::test]
  async fn errors() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let repository = &fixture.repository;

    let session = SessionId::generate();

    assert_eq!(
      orchestrator.prompt(session, "foo").unwrap_err().to_string(),
      format!("session `{session}` is not live"),
    );

    let thread = ThreadId::generate();

    assert_eq!(
      orchestrator
        .start_session(thread, &"foo".parse().unwrap())
        .await
        .unwrap_err()
        .to_string(),
      format!("thread `{thread}` not found"),
    );

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator.open_project(repository).await.unwrap(),
        "foo",
      )
      .unwrap();

    assert_eq!(
      orchestrator
        .start_session(thread, &"baz".parse().unwrap())
        .await
        .unwrap_err()
        .to_string(),
      "harness `baz` not found",
    );
  }

  #[tokio::test]
  async fn harnesses() {
    let fixture = Fixture::default();

    assert_eq!(
      fixture
        .orchestrator
        .execute(None, Command::Harnesses)
        .await
        .unwrap(),
      Response::Harnesses {
        harnesses: vec!["foo".parse().unwrap(), "bar".parse().unwrap()],
      },
    );
  }

  #[tokio::test]
  async fn subscribe() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    assert_eq!(
      orchestrator
        .open_project(&fixture.repository)
        .await
        .unwrap(),
      project,
    );

    let thread = orchestrator
      .create_thread(CommandId::generate(), project, "foo")
      .unwrap();

    let (records, mut events) = orchestrator.subscribe(0).unwrap();

    assert_eq!(
      records
        .iter()
        .map(|record| record.sequence)
        .collect::<Vec<u64>>(),
      [1, 2],
    );

    assert_eq!(orchestrator.subscribe(2).unwrap().0, []);

    orchestrator
      .close_thread(CommandId::generate(), thread)
      .unwrap();

    let record = events.recv().await.unwrap();

    assert!(record.at.is_some());

    assert_eq!(
      Record { at: None, ..record },
      Record {
        at: None,
        event: Event::ThreadClosed { id: thread },
        sequence: 3,
      },
    );
  }

  #[tokio::test]
  async fn recover() {
    let dir = TempDir::new().unwrap();

    let data = Utf8Path::from_path(dir.path()).unwrap();

    let approval = ApprovalId::generate();

    let project = ProjectId::generate();

    let run = RunId::generate();

    let session = SessionId::generate();

    let thread = ThreadId::generate();

    let mut store = Store::open(&data.join("mikage.db")).unwrap();

    for event in [
      Event::ProjectCreated {
        id: project,
        name: "foo".into(),
        root: "/foo".into(),
      },
      Event::ThreadCreated {
        id: thread,
        pending: false,
        project,
        title: "bar".into(),
        worktree: "/baz".into(),
      },
      Event::SessionStarted {
        harness: "foo".parse().unwrap(),
        id: session,
        thread,
      },
      Event::RunStarted {
        id: run,
        prompt: "foo".into(),
        session,
      },
      Event::ApprovalRequested {
        id: approval,
        options: Vec::new(),
        session,
        title: "foo".into(),
      },
    ] {
      store.append(Timestamp::from(1), event).unwrap();
    }

    drop(store);

    let state = Orchestrator::open(data, Vec::new())
      .unwrap()
      .state()
      .borrow()
      .clone();

    assert_eq!(
      state.runs()[&run].state,
      RunState::Failed {
        message: "server restarted".into(),
      },
    );

    assert_eq!(
      state.approvals()[&approval].response,
      Some(ApprovalResponse::Declined),
    );

    assert_eq!(state.sessions()[&session].state, SessionState::Ended);
  }

  #[tokio::test]
  async fn effects_resume_after_restart() {
    let fixture = Fixture::default();

    let dir = TempDir::new().unwrap();

    let data = Utf8Path::from_path(dir.path()).unwrap();

    let project = ProjectId::generate();

    let thread = ThreadId::generate();

    let worktree = data.join("worktrees").join(thread.to_string());

    Store::open(&data.join("mikage.db"))
      .unwrap()
      .commit(
        Timestamp::from(1),
        Commit {
          enqueue: vec![Orchestrator::enqueue(
            CommandId::generate(),
            &Effect::AddWorktree { thread },
          )],
          events: vec![
            Event::ProjectCreated {
              id: project,
              name: "foo".into(),
              root: fixture.repository.clone(),
            },
            Event::ThreadCreated {
              id: thread,
              pending: true,
              project,
              title: "bar".into(),
              worktree: worktree.clone(),
            },
          ],
          ..Commit::default()
        },
      )
      .unwrap();

    Orchestrator::open(data, Vec::new())
      .unwrap()
      .state()
      .wait_for(|state| {
        state.threads()[&thread].worktree_state == WorktreeState::Ready
      })
      .await
      .unwrap();

    assert!(worktree.join(".git").is_file());
  }

  #[tokio::test]
  async fn receipts() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let request = CommandId::generate();

    let create = || {
      orchestrator.execute(
        Some(request),
        Command::CreateThread {
          project,
          title: "foo".into(),
        },
      )
    };

    let response = create().await.unwrap();

    assert_eq!(create().await.unwrap(), response);

    assert_eq!(orchestrator.state().borrow().threads().len(), 1);
  }

  #[tokio::test]
  async fn session() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let repository = &fixture.repository;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator.open_project(repository).await.unwrap(),
        "foo",
      )
      .unwrap();

    let worktree = orchestrator.state().borrow().threads()[&thread]
      .worktree
      .clone();

    assert_eq!(
      worktree,
      orchestrator
        .0
        .data
        .join("worktrees")
        .join(thread.to_string()),
    );

    let session = orchestrator
      .start_session(thread, &"foo".parse().unwrap())
      .await
      .unwrap();

    assert!(worktree.join(".git").exists());

    let mut updates = orchestrator.updates();

    let run = orchestrator.prompt(session, "bar").unwrap();

    let approval = *orchestrator
      .state()
      .wait_for(|state| state.pending_approvals().count() > 0)
      .await
      .unwrap()
      .pending_approvals()
      .next()
      .unwrap()
      .0;

    orchestrator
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

    orchestrator
      .state()
      .wait_for(|state| state.runs()[&run].state != RunState::Running)
      .await
      .unwrap();

    orchestrator.end_session(session).await.unwrap();

    assert_eq!(
      std::fs::read_to_string(
        orchestrator
          .0
          .data
          .join("logs")
          .join(format!("{session}.log"))
      )
      .unwrap(),
      "foo\n",
    );

    orchestrator
      .close_thread(CommandId::generate(), thread)
      .unwrap();

    for _ in 0..100 {
      if !worktree.exists() {
        break;
      }

      tokio::time::sleep(Duration::from_millis(10)).await;
    }

    assert!(!worktree.exists());

    let state = orchestrator.state().borrow().clone();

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

    assert_eq!(
      state.runs()[&run],
      Run {
        prompt: "bar".into(),
        session,
        state: RunState::Completed {
          stop_reason: StopReason::EndTurn,
        },
        transcript: vec![Item::Message {
          text: "hello".into(),
        }]
        .into(),
      },
    );

    assert_eq!(state.sessions()[&session].state, SessionState::Ended);

    assert_eq!(state.threads()[&thread].state, ThreadState::Closed);
  }
}
