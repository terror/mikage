use {
  super::*,
  mikage_protocol::{Capabilities, CommitState},
  mikage_provider::{BoxFuture, TurnInput},
  std::collections::VecDeque,
};

const ROUNDS: u64 = 10;

#[derive(Clone, Copy, Debug)]
enum Step {
  Ask,
  Close,
  Commit,
  End,
  Finish,
  Reopen,
  Rewind,
  Send,
  Steer,
  Stop,
  Wake,
}

impl Step {
  const ALL: [Self; 13] = [
    Self::Ask,
    Self::Close,
    Self::Commit,
    Self::End,
    Self::Finish,
    Self::Finish,
    Self::Reopen,
    Self::Rewind,
    Self::Send,
    Self::Send,
    Self::Steer,
    Self::Stop,
    Self::Wake,
  ];
}

struct Random(u64);

impl Random {
  fn pick<T: Copy>(&mut self, items: &[T]) -> T {
    self.0 ^= self.0 << 13;
    self.0 ^= self.0 >> 7;
    self.0 ^= self.0 << 17;

    let len = u64::try_from(items.len()).unwrap();

    items[usize::try_from(self.0 % len).unwrap()]
  }
}

#[derive(Default)]
struct Agents {
  free: bool,
  open: HashMap<SessionId, Agent>,
}

struct Agent {
  current: Option<RunId>,
  cwd: Utf8PathBuf,
  events: mpsc::UnboundedSender<ProviderEvent>,
  half: Option<Utf8PathBuf>,
  stopped: HashSet<RunId>,
  waiting: VecDeque<RunId>,
}

impl Agent {
  fn advance(&mut self, free: bool) {
    while self.current.is_none()
      && let Some(run) = self.waiting.pop_front()
    {
      let half = self.cwd.join(format!("half-{run}"));

      std::fs::write(&half, "").unwrap();

      self.current = Some(run);

      self.half = Some(half);

      if self.stopped.contains(&run) {
        self.end(TurnOutcome::cancelled());
      } else if free {
        self.end(TurnOutcome::ended());
      }
    }
  }

  fn end(&mut self, outcome: TurnOutcome) {
    if let Some(half) = self.half.take() {
      std::fs::remove_file(half).unwrap();
    }

    if let Some(run) = self.current.take() {
      self
        .events
        .send(ProviderEvent::TurnEnded { outcome, run })
        .ok();
    }
  }
}

#[derive(Clone, Default)]
struct Foo(Arc<Mutex<Agents>>);

impl Foo {
  fn ask(&self, session: SessionId) {
    let agents = self.0.lock().unwrap();

    if let Some(agent) = agents.open.get(&session) {
      agent
        .events
        .send(ProviderEvent::RequestOpened {
          ask: mikage_provider::Ask {
            detail: ToolDetail::default(),
            input: false,
            options: Vec::new(),
            title: "foo".into(),
          },
          request: ApprovalId::generate(),
          run: agent.current.unwrap_or_else(RunId::generate),
        })
        .ok();
    }
  }

  fn finish(&self, session: SessionId) {
    let mut agents = self.0.lock().unwrap();

    let free = agents.free;

    if let Some(agent) = agents.open.get_mut(&session) {
      agent.end(TurnOutcome::ended());
      agent.advance(free);
    }
  }

  fn free(&self, free: bool) {
    let mut agents = self.0.lock().unwrap();

    agents.free = free;

    if free {
      for agent in agents.open.values_mut() {
        agent.end(TurnOutcome::ended());
        agent.advance(free);
      }
    }
  }

  fn wake(&self, session: SessionId) {
    let mut agents = self.0.lock().unwrap();

    if agents.free {
      return;
    }

    if let Some(agent) = agents.open.get_mut(&session)
      && agent.current.is_none()
    {
      let run = RunId::generate();

      agent.current = Some(run);

      agent
        .events
        .send(ProviderEvent::TurnStarted { notice: None, run })
        .ok();
    }
  }
}

impl Driver for Foo {
  fn open(
    &self,
    request: OpenSession,
  ) -> BoxFuture<'_, mikage_provider::Result<Opened>> {
    let (sender, events) = mpsc::unbounded_channel();

    let id = request
      .log
      .file_stem()
      .unwrap()
      .parse::<SessionId>()
      .unwrap();

    self.0.lock().unwrap().open.insert(
      id,
      Agent {
        current: None,
        cwd: request.cwd,
        events: sender,
        half: None,
        stopped: HashSet::new(),
        waiting: VecDeque::new(),
      },
    );

    let session = Bar {
      agents: self.clone(),
      capabilities: Capabilities::default(),
      id,
    };

    Box::pin(async move {
      tokio::task::yield_now().await;

      Ok(Opened {
        events,
        native: "bar".into(),
        options: Vec::new(),
        session: Box::new(session),
      })
    })
  }

  fn probe(&self, _: &Harness) -> BoxFuture<'_, Probe> {
    Box::pin(async { Probe::new(ProbeStatus::Ready) })
  }

  fn sign_in(
    &self,
    _: Harness,
    _: String,
  ) -> BoxFuture<'_, mikage_provider::Result> {
    unreachable!();
  }

  fn text(
    &self,
    _: &Harness,
    _: Generation,
  ) -> BoxFuture<'_, mikage_provider::Result<String, mikage_provider::BoxError>>
  {
    Box::pin(async { Ok("foo".into()) })
  }
}

struct Bar {
  agents: Foo,
  capabilities: Capabilities,
  id: SessionId,
}

impl Bar {
  fn agent<T>(&self, action: impl FnOnce(&mut Agent, bool) -> T) -> T {
    let mut agents = self.agents.0.lock().unwrap();

    let free = agents.free;

    action(agents.open.get_mut(&self.id).unwrap(), free)
  }
}

impl Session for Bar {
  fn capabilities(&self) -> &Capabilities {
    &self.capabilities
  }

  fn close(&self) -> BoxFuture<'_, ()> {
    Box::pin(async {
      tokio::task::yield_now().await;

      let agent = self.agents.0.lock().unwrap().open.remove(&self.id);

      if let Some(mut agent) = agent {
        agent.end(TurnOutcome::session_ended());
      }
    })
  }

  fn configure(
    &self,
    _: String,
    _: String,
  ) -> BoxFuture<'_, mikage_provider::Result<Vec<ConfigOption>>> {
    unreachable!();
  }

  fn interrupt(&self, run: RunId) -> mikage_provider::Result {
    self.agent(|agent, free| {
      agent.stopped.insert(run);

      if agent.current == Some(run) {
        agent.end(TurnOutcome::cancelled());
        agent.advance(free);
      }
    });

    Ok(())
  }

  fn respond(
    &self,
    _: ApprovalId,
    _: ApprovalResponse,
  ) -> BoxFuture<'_, mikage_provider::Result> {
    Box::pin(async { Ok(()) })
  }

  fn start_turn(&self, turn: TurnInput) -> mikage_provider::Result {
    self.agent(|agent, free| {
      agent.waiting.push_back(turn.run);
      agent.advance(free);
    });

    Ok(())
  }

  fn steer(&self, _: RunId, _: TurnInput) -> mikage_provider::Result {
    unreachable!();
  }
}

async fn apply(
  orchestrator: Orchestrator,
  agents: Foo,
  thread: ThreadId,
  step: Step,
  files: bool,
) {
  let state = orchestrator.state().borrow().clone();

  let session = state.live_sessions(thread).next().map(|(id, _)| id);

  let command = CommandId::generate();

  match step {
    Step::Ask => {
      if let Some(session) = session {
        agents.ask(session);
      }
    }
    Step::Close => {
      orchestrator.close_thread(command, thread).await.ok();
    }
    Step::Commit => {
      std::fs::write(
        state.threads()[&thread].worktree.join(command.to_string()),
        "",
      )
      .ok();

      orchestrator
        .commit_changes(command, thread, Some("foo"), Publish::Commit)
        .ok();
    }
    Step::End => {
      if let Some(session) = session {
        orchestrator.end_session(session).await.ok();
      }
    }
    Step::Finish => {
      if let Some(session) = session {
        agents.finish(session);
      }
    }
    Step::Reopen => {
      orchestrator.reopen_thread(command, thread).ok();
    }
    Step::Rewind => {
      if let Some((run, _)) = state.last_run(thread) {
        orchestrator.rewind(command, run, files).await.ok();
      }
    }
    Step::Send | Step::Steer => {
      orchestrator
        .send(
          command,
          thread,
          "foo".parse().unwrap(),
          "foo".into(),
          Vec::new(),
          matches!(step, Step::Steer),
        )
        .await
        .ok();
    }
    Step::Stop => {
      if let Some((run, _)) = state.last_run(thread) {
        orchestrator.cancel(run).await.ok();
      }
    }
    Step::Wake => {
      if let Some(session) = session {
        agents.wake(session);
      }
    }
  }
}

#[tokio::test]
async fn interleavings() {
  let agents = Foo::default();

  let fixture = Fixture::open(
    agents.clone(),
    vec![Harness {
      text: None,
      ..Fixture::harness("foo", &[])
    }],
    Timing {
      backoff: Duration::from_millis(1),
      ..Timing::default()
    },
  );

  let orchestrator = &fixture.orchestrator;

  for args in [
    ["config", "user.name", "foo"],
    ["config", "user.email", "foo@bar"],
    ["config", "commit.gpgsign", "false"],
  ] {
    assert!(
      process::Command::new("git")
        .arg("-C")
        .arg(&fixture.repository)
        .args(args)
        .status()
        .unwrap()
        .success()
    );
  }

  let project = fixture.project().await;

  let create = async || {
    orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap()
  };

  let (parent, other) = (create().await, create().await);

  let child = ThreadId::generate();

  let worktree = orchestrator.state().borrow().threads()[&parent]
    .worktree
    .clone();

  orchestrator
    .log()
    .append(Event::ThreadCreated {
      id: child,
      parent: Some(parent),
      pending: false,
      project,
      title: "bar".into(),
      worktree,
    })
    .unwrap();

  let threads = [parent, child, other];

  let settled = async || {
    fixture
      .wait(|state| {
        threads.iter().all(|thread| {
          let current = &state.threads()[thread];

          !current.worktree_state.pending()
            && !matches!(current.commit, Some(CommitState::Committing { .. }))
            && state
              .runs()
              .values()
              .all(|run| run.thread != *thread || !run.state.is_active())
        })
      })
      .await
  };

  settled().await;

  for seed in 1..=ROUNDS {
    let mut random = Random(seed);

    let steps = (0..12)
      .map(|_| (random.pick(&[0, 1, 2]), random.pick(&Step::ALL)))
      .collect::<Vec<(usize, Step)>>();

    eprintln!("seed {seed}: {steps:?}");

    let mut commands = JoinSet::new();

    for (thread, step) in steps {
      commands.spawn(apply(
        orchestrator.clone(),
        agents.clone(),
        threads[thread],
        step,
        threads[thread] == other,
      ));

      for _ in 0..random.pick(&[0, 1, 4, 64, 1024]) {
        tokio::task::yield_now().await;
      }
    }

    agents.free(true);

    tokio::time::timeout(Duration::from_secs(5), commands.join_all())
      .await
      .expect("a command never answered");

    for thread in threads {
      orchestrator.resume(CommandId::generate(), thread).ok();
      orchestrator
        .reopen_thread(CommandId::generate(), thread)
        .ok();
    }

    let state = settled().await;

    agents.free(false);

    for thread in threads {
      assert_eq!(
        state.threads()[&thread].worktree_state,
        WorktreeState::Ready,
      );
    }

    for run in state.runs().values() {
      if let RunState::Failed { message } = &run.state {
        assert_eq!(message, "session ended");
      }
    }

    let half = process::Command::new("git")
      .arg("-C")
      .arg(&fixture.repository)
      .args(["log", "--branches", "--format=%H", "--", "half-*"])
      .output()
      .unwrap();

    assert_eq!(String::from_utf8(half.stdout).unwrap(), "");
  }
}
