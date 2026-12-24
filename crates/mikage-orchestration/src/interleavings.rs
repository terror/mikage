use {
  super::*,
  mikage_protocol::{Capabilities, CommitState},
  mikage_provider::{BoxFuture, TurnInput},
  std::{collections::VecDeque, ops::Range},
  strum::{EnumIter, IntoEnumIterator},
};

#[derive(Clone, Copy, Debug, EnumIter)]
enum Step {
  Ask,
  Close,
  Commit,
  End,
  Finish,
  Move,
  Promote,
  Reopen,
  Rewind,
  Send,
  Steer,
  Stop,
  Wake,
}

impl Step {
  fn refused(self, error: &Error) -> bool {
    let error = match error {
      Error::RunNoCheckpoint { .. }
      | Error::RunRewound { .. }
      | Error::WorktreeShared { .. } => return matches!(self, Self::Rewind),
      Error::RunNotRunning { .. } => return matches!(self, Self::Stop),
      Error::SessionNotLive { .. } => {
        return matches!(self, Self::End | Self::Stop);
      }
      Error::State { source, .. }
      | Error::Storage {
        source: mikage_storage::Error::State { source, .. },
        ..
      } => source,
      _ => return false,
    };

    match error {
      StateError::CommitPending { .. }
      | StateError::WorktreeNotReady { .. } => matches!(self, Self::Commit),
      StateError::RunMove { .. } | StateError::RunSteering { .. } => {
        matches!(self, Self::Move)
      }
      StateError::RunNotQueued { .. } => {
        matches!(self, Self::Move | Self::Promote)
      }
      StateError::RunSteers { .. } => matches!(self, Self::Promote),
      StateError::ThreadClosed { .. } => {
        matches!(self, Self::Close | Self::Commit | Self::Rewind)
      }
      StateError::ThreadOpen { .. } => matches!(self, Self::Reopen),
      StateError::ThreadRunning { .. } => matches!(self, Self::Rewind),
      _ => false,
    }
  }
}

struct Random(u64);

impl Random {
  fn new(seed: u64) -> Self {
    Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15))
  }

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

  fn die(&self) {
    for agent in self.0.lock().unwrap().open.values_mut() {
      agent.end(TurnOutcome::cancelled());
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

struct Round {
  agents: Foo,
  crash: usize,
  fixture: Fixture,
  random: Random,
  seed: u64,
  steps: Vec<(ThreadId, Step)>,
  threads: [ThreadId; 3],
}

impl Round {
  const SEEDS: [u64; 6] = [14, 38, 104, 129, 131, 135];

  const STEPS: usize = 20;

  async fn apply(
    orchestrator: Orchestrator,
    agents: Foo,
    thread: ThreadId,
    step: Step,
    files: bool,
  ) {
    let state = orchestrator.state().borrow().clone();

    let session = state.live_sessions(thread).next().map(|(id, _)| id);

    let run = state.last_run(thread).map(|(id, _)| id);

    let queued = state
      .queue(thread)
      .into_iter()
      .map(|(id, _)| id)
      .collect::<Vec<RunId>>();

    let command = CommandId::generate();

    let result = match (step, session, run) {
      (Step::Ask, Some(session), _) => {
        agents.ask(session);
        Ok(())
      }
      (Step::Close, _, _) => orchestrator.close_thread(command, thread).await,
      (Step::Commit, _, _) => {
        let path = state.threads()[&thread].worktree.join(command.to_string());

        if let Err(error) = std::fs::write(path, "") {
          assert_eq!(error.kind(), io::ErrorKind::NotFound);
        }

        orchestrator.commit_changes(
          command,
          thread,
          None,
          None,
          Some("foo"),
          Publish::Commit,
        )
      }
      (Step::End, Some(session), _) => orchestrator.end_session(session).await,
      (Step::Finish, Some(session), _) => {
        agents.finish(session);
        Ok(())
      }
      (Step::Move, _, _) => match queued[..] {
        [first, .., last] => orchestrator.decide(&Command::MoveRun {
          before: Some(first),
          run: last,
        }),
        _ => Ok(()),
      },
      (Step::Promote, _, _) => match queued.last() {
        Some(last) => orchestrator.steer_run(command, *last).await,
        None => Ok(()),
      },
      (Step::Reopen, _, _) => orchestrator.reopen_thread(command, thread),
      (Step::Rewind, _, Some(run)) => {
        orchestrator.rewind(command, run, files).await
      }
      (Step::Send | Step::Steer, _, _) => orchestrator
        .send(
          command,
          thread,
          "foo".parse().unwrap(),
          "foo".into(),
          Vec::new(),
          if matches!(step, Step::Steer) {
            SendMode::Steer
          } else {
            SendMode::Queue
          },
        )
        .await
        .map(|_| ()),
      (Step::Stop, _, Some(run)) => orchestrator.cancel(run).await,
      (Step::Wake, Some(session), _) => {
        agents.wake(session);
        Ok(())
      }
      (
        Step::Ask
        | Step::End
        | Step::Finish
        | Step::Rewind
        | Step::Stop
        | Step::Wake,
        _,
        _,
      ) => Ok(()),
    };

    if let Err(error) = result {
      assert!(step.refused(&error), "{step:?}: {}", ErrorChain(&error));
    }
  }

  fn block_on<T>(future: impl Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread()
      .enable_all()
      .build()
      .unwrap()
      .block_on(future)
  }

  async fn finish(&mut self, steps: Range<usize>) {
    let commands = self.play(steps).await;

    let orchestrator = &self.fixture.orchestrator;

    self.agents.free(true);

    tokio::time::timeout(Duration::from_secs(5), commands.join_all())
      .await
      .expect("a command never answered");

    for thread in self.threads {
      if orchestrator.log().thread(thread).unwrap().paused() {
        orchestrator.resume(CommandId::generate(), thread).unwrap();
      }

      if !orchestrator.log().thread(thread).unwrap().is_open() {
        orchestrator
          .reopen_thread(CommandId::generate(), thread)
          .unwrap();
      }
    }

    let state = self.settled().await;

    for thread in self.threads {
      assert_eq!(
        state.threads()[&thread].worktree_state,
        WorktreeState::Ready,
      );
    }

    for run in state.runs().values() {
      if let RunState::Failed { message } = &run.state {
        assert!(
          ["server restarted", "session ended"].contains(&message.as_str()),
          "{message}",
        );
      }
    }

    assert_eq!(
      Checkout::new(&self.fixture.repository).git(&[
        "log",
        "--branches",
        "--format=%H",
        "--",
        "half-*",
      ]),
      "",
    );
  }

  fn harnesses() -> Vec<Harness> {
    vec![Harness {
      text: None,
      ..Fixture::harness("foo", &[])
    }]
  }

  async fn new(seed: u64) -> Self {
    let agents = Foo::default();

    let fixture =
      Fixture::open(agents.clone(), Self::harnesses(), Self::timing());

    let (parent, other) = (fixture.thread().await, fixture.thread().await);

    let child = ThreadId::generate();

    let Thread {
      project, worktree, ..
    } = fixture.orchestrator.log().thread(parent).unwrap();

    fixture
      .orchestrator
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

    let mut random = Random::new(seed);

    let weighted = Step::iter()
      .flat_map(|step| std::iter::repeat_n(step, random.pick(&[0, 1, 2, 4])))
      .collect::<Vec<Step>>();

    let steps = (0..Self::STEPS)
      .map(|_| (random.pick(&threads), random.pick(&weighted)))
      .collect::<Vec<(ThreadId, Step)>>();

    let crash = random.pick(&[4, 8, 12, 16]);

    let round = Self {
      agents,
      crash,
      fixture,
      random: Random::new(!seed),
      seed,
      steps,
      threads,
    };

    round.settled().await;

    round
  }

  async fn play(&mut self, steps: Range<usize>) -> JoinSet<()> {
    let mut commands = JoinSet::new();

    for (thread, step) in &self.steps[steps] {
      commands.spawn(Self::apply(
        self.fixture.orchestrator.clone(),
        self.agents.clone(),
        *thread,
        *step,
        *thread == self.threads[2],
      ));

      for _ in 0..self.random.pick(&[0, 1, 4, 64, 1024]) {
        tokio::task::yield_now().await;
      }

      while let Some(command) = commands.try_join_next() {
        command.unwrap();
      }
    }

    commands
  }

  fn restart(&mut self) {
    let before = self.fixture.state();

    self.agents.die();

    self.agents = Foo::default();

    self.fixture.restart(
      self.agents.clone(),
      Self::harnesses(),
      Self::timing(),
    );

    let after = self.fixture.state();

    for (id, run) in before.runs() {
      let expected = if run.state == RunState::Running {
        RunState::Failed {
          message: "server restarted".into(),
        }
      } else {
        run.state.clone()
      };

      assert_eq!(after.runs()[id].state, expected, "run `{id}`");
    }

    for (id, thread) in before.threads() {
      let restarted = &after.threads()[id];

      assert_eq!(
        (&restarted.commit, &restarted.worktree_state),
        (&thread.commit, &thread.worktree_state),
        "thread `{id}`",
      );
    }

    assert_eq!(after.pending_approvals().count(), 0);

    assert!(
      after
        .sessions()
        .values()
        .all(|session| session.state == SessionState::Ended)
    );
  }

  fn run(seed: u64) {
    let mut round = Self::block_on(async {
      let mut round = Self::new(seed).await;

      let steps = 0..round.crash;

      drop(round.play(steps).await);

      round
    });

    Self::block_on(async {
      round.restart();

      let steps = round.crash..Self::STEPS;

      round.finish(steps).await;
    });
  }

  async fn settled(&self) -> State {
    self
      .fixture
      .wait(|state| {
        self.threads.iter().all(|thread| {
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
  }

  fn timing() -> Timing {
    Timing {
      backoff: Duration::from_millis(1),
      ..Timing::default()
    }
  }
}

impl Drop for Round {
  fn drop(&mut self) {
    if !std::thread::panicking() {
      return;
    }

    eprintln!("seed {}: {:#?}", self.seed, self.steps);

    for record in self.fixture.orchestrator.log().store().records(0).unwrap() {
      eprintln!("{}: {:?}", record.sequence, record.event);
    }
  }
}

#[test]
fn interleavings() {
  let failed = std::thread::scope(|scope| {
    Round::SEEDS
      .map(|seed| scope.spawn(move || Round::run(seed)))
      .into_iter()
      .filter_map(|round| round.join().err())
      .count()
  });

  assert_eq!(failed, 0, "rounds failed");
}

#[tokio::test]
async fn wake_after_start() {
  let agents = Foo::default();

  let fixture =
    Fixture::open(agents.clone(), Round::harnesses(), Round::timing());

  let session = fixture.session(fixture.thread().await).await;

  agents.wake(session);

  let run = fixture.run(fixture.prompt(session, "foo"));

  run.cancel().await;

  run.cancelled().await;
}
