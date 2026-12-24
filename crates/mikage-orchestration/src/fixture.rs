use {
  super::*, mikage_provider::TextCommand, mikage_provider_acp::fake::Fake,
  std::panic::Location, tempfile::TempDir,
};

pub struct Fixture {
  _dir: TempDir,
  pub data: Utf8PathBuf,
  pub orchestrator: Orchestrator,
  pub repository: Utf8PathBuf,
  runs: Mutex<BTreeMap<RunId, bool>>,
}

impl Fixture {
  pub(crate) const DEADLINE: Duration = Duration::from_secs(5);

  pub async fn configure(&self, changes: Vec<Change>) {
    self
      .orchestrator
      .execute(None, Command::ConfigureSettings { changes })
      .await
      .unwrap();
  }

  pub async fn create(
    &self,
    project: ProjectId,
    title: &str,
  ) -> ThreadHandle<'_> {
    self
      .create_in(project, title, Placement::Worktree { base: None })
      .await
  }

  pub async fn create_in(
    &self,
    project: ProjectId,
    title: &str,
    placement: Placement,
  ) -> ThreadHandle<'_> {
    let thread = self
      .orchestrator
      .create_thread(CommandId::generate(), project, title, placement)
      .await
      .unwrap();

    self.handle(thread)
  }

  pub(crate) fn expect(&self, run: RunId, state: &RunState) {
    if let RunState::Failed { .. } = state {
      self.runs.lock().unwrap().insert(run, true);
    }
  }

  pub fn handle(&self, id: ThreadId) -> ThreadHandle<'_> {
    ThreadHandle::new(self, id)
  }

  pub fn harness(name: &str, env: &[(&str, &str)]) -> Harness {
    Harness {
      args: Vec::new(),
      driver: DriverKind::Acp,
      enabled: true,
      env: env
        .iter()
        .map(|(key, value)| ((*key).into(), (*value).into()))
        .collect::<BTreeMap<String, String>>(),
      exposure: Exposure::Direct,
      instructions: Instructions::Prompt,
      label: name.into(),
      name: name.parse().unwrap(),
      program: Fake::PROGRAM.into(),
      text: Some(TextCommand {
        args: vec!["text".into()],
        model: None,
        program: Fake::PROGRAM.into(),
      }),
      versions: Versions::default(),
    }
  }

  pub fn new(timing: Timing) -> Self {
    Self::setup().timing(timing).open()
  }

  pub fn open(
    driver: impl Driver,
    harnesses: Vec<Harness>,
    timing: Timing,
  ) -> Self {
    Self::serve(driver, harnesses, timing, None)
  }

  pub async fn project(&self) -> ProjectId {
    self
      .orchestrator
      .open_project(&self.repository)
      .await
      .unwrap()
  }

  pub fn prompt(&self, session: SessionId, text: &str) -> RunId {
    let run = RunId::generate();

    assert_eq!(
      self
        .orchestrator
        .start(session, run, text, Vec::new())
        .unwrap(),
      Start::Started,
    );

    run
  }

  pub fn restart(
    &mut self,
    driver: impl Driver,
    harnesses: Vec<Harness>,
    timing: Timing,
  ) {
    let database = self.data.join("mikage.redb");

    let copy = database.with_extension("copy");

    std::fs::copy(&database, &copy).unwrap();

    std::fs::rename(copy, database).unwrap();

    self.orchestrator =
      Orchestrator::open(&self.data, driver, harnesses, timing).unwrap();

    self.orchestrator.serve(None);
  }

  pub fn run(&self, id: RunId) -> RunHandle<'_> {
    self.runs.lock().unwrap().entry(id).or_default();

    RunHandle::new(self, id)
  }

  pub async fn send(&self, thread: ThreadId, text: &str) -> RunId {
    self
      .orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        text.into(),
        Vec::new(),
        SendMode::Queue,
      )
      .await
      .unwrap()
  }

  pub(crate) fn serve(
    driver: impl Driver,
    harnesses: Vec<Harness>,
    timing: Timing,
    tools: Option<Arc<dyn ToolServer>>,
  ) -> Self {
    let dir = TempDir::new().unwrap();

    let root =
      Utf8PathBuf::try_from(dir.path().canonicalize().unwrap()).unwrap();

    let repository = root.join("repository");

    Checkout::create(&repository);

    let data = root.join("data");

    let orchestrator =
      Orchestrator::open(&data, driver, harnesses, timing).unwrap();

    orchestrator.serve(tools);

    Self {
      _dir: dir,
      orchestrator,
      data,
      repository,
      runs: Mutex::default(),
    }
  }

  pub async fn session(&self, thread: ThreadId) -> SessionId {
    self
      .orchestrator
      .start_session(thread, &"foo".parse().unwrap())
      .await
      .unwrap()
  }

  pub fn setup() -> Setup {
    Setup::default()
  }

  pub async fn start(&self) -> ThreadHandle<'_> {
    self.create(self.project().await, "foo").await
  }

  #[must_use]
  pub fn state(&self) -> State {
    self.orchestrator.state().borrow().clone()
  }

  pub async fn thread(&self) -> ThreadId {
    self.start().await.id
  }

  pub(crate) async fn until(
    &self,
    predicate: impl FnMut(&State) -> bool,
  ) -> Result<State, State> {
    let mut state = self.orchestrator.state();

    let reached =
      tokio::time::timeout(Self::DEADLINE, state.wait_for(predicate))
        .await
        .map(|state| state.unwrap().clone());

    reached.map_err(|_| self.state())
  }

  #[track_caller]
  pub fn wait(
    &self,
    predicate: impl FnMut(&State) -> bool,
  ) -> impl Future<Output = State> {
    let caller = Location::caller();

    async move {
      self.until(predicate).await.unwrap_or_else(|state| {
        panic!("{caller}: timed out waiting for state, last {state:#?}")
      })
    }
  }

  pub fn with_harnesses(harnesses: Vec<Harness>) -> Self {
    Self::setup().harnesses(harnesses).open()
  }
}

impl Default for Fixture {
  fn default() -> Self {
    Self::setup().open()
  }
}

impl Drop for Fixture {
  fn drop(&mut self) {
    if std::thread::panicking() {
      return;
    }

    let (live, replayed) = self.orchestrator.log().replay();

    assert_eq!(replayed, live, "replaying the event log changed the state");

    for (id, expected) in self.runs.lock().unwrap().iter() {
      if let Some(run) = live.runs().get(id)
        && let RunState::Failed { message } = &run.state
      {
        assert!(
          expected,
          "run `{}` failed and the test never said so: {message}",
          run.prompt,
        );
      }
    }
  }
}
