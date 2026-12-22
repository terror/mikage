use {
  super::*, mikage_provider::TextCommand, mikage_provider_acp::Acp,
  tempfile::TempDir,
};

pub struct Fixture {
  _dir: TempDir,
  pub data: Utf8PathBuf,
  pub orchestrator: Orchestrator,
  pub repository: Utf8PathBuf,
}

impl Fixture {
  pub const AGENT: &str = include_str!("../../../tests/fake-agent.sh");

  const DEADLINE: Duration = Duration::from_secs(5);

  pub fn harness(name: &str, env: &[(&str, &str)]) -> Harness {
    Harness {
      args: vec!["-c".into(), Self::AGENT.into()],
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
      program: "sh".into(),
      text: Some(TextCommand {
        args: vec!["-c".into(), Self::AGENT.into(), "text".into()],
        model: None,
        program: "sh".into(),
      }),
      versions: Versions::default(),
    }
  }

  pub fn new(timing: Timing) -> Self {
    Self::open(
      Acp,
      vec![
        Self::harness("foo", &[]),
        Self::harness("bar", &[]),
        Self::harness(
          "auth",
          &[(
            "FAKE_AGENT_ERROR",
            r#"{"code":-32000,"message":"Authentication required"}"#,
          )],
        ),
      ],
      timing,
    )
  }

  pub fn open(
    driver: impl Driver,
    harnesses: Vec<Harness>,
    timing: Timing,
  ) -> Self {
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
        std::process::Command::new("git")
          .arg("-C")
          .arg(&repository)
          .args(args)
          .status()
          .unwrap()
          .success()
      );
    }

    let data = root.join("data");

    let orchestrator =
      Orchestrator::open(&data, driver, harnesses, timing).unwrap();

    Self {
      _dir: dir,
      orchestrator,
      data,
      repository,
    }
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

  pub async fn send(&self, thread: ThreadId, text: &str) -> RunId {
    self
      .orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        text.into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap()
  }

  pub async fn thread(&self) -> ThreadId {
    self
      .orchestrator
      .create_thread(CommandId::generate(), self.project().await, "foo", None)
      .await
      .unwrap()
  }

  pub async fn wait(&self, predicate: impl FnMut(&State) -> bool) -> State {
    tokio::time::timeout(
      Self::DEADLINE,
      self.orchestrator.state().wait_for(predicate),
    )
    .await
    .expect("timed out waiting for state")
    .unwrap()
    .clone()
  }

  pub fn with_harnesses(harnesses: Vec<Harness>) -> Self {
    Self::open(Acp, harnesses, Timing::default())
  }
}

impl Default for Fixture {
  fn default() -> Self {
    Self::new(Timing::default())
  }
}

impl Drop for Fixture {
  fn drop(&mut self) {
    if std::thread::panicking() {
      return;
    }

    let (live, replayed) = self.orchestrator.log().replay();

    assert_eq!(replayed, live, "replaying the event log changed the state");
  }
}
