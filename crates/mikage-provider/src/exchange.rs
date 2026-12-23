use {super::*, std::panic::Location, tempfile::TempDir};

#[must_use]
pub struct Exchange {
  _dir: TempDir,
  closed: bool,
  events: mpsc::UnboundedReceiver<ProviderEvent>,
  pub native: String,
  pub options: Vec<ConfigOption>,
  pub session: Box<dyn Session>,
}

impl Exchange {
  const DEADLINE: Duration = Duration::from_secs(5);

  #[track_caller]
  pub fn asks(
    &mut self,
    run: RunId,
  ) -> impl Future<Output = (ApprovalId, Ask)> {
    let caller = Location::caller();

    async move {
      match self.next(caller, "a request").await {
        ProviderEvent::RequestOpened {
          ask,
          request,
          run: actual,
        } if actual == run => (request, ask),
        event => {
          panic!("{caller}: expected a request of run `{run}`, got {event:?}")
        }
      }
    }
  }

  #[track_caller]
  pub fn close(
    &mut self,
    expected: impl IntoIterator<Item = ProviderEvent>,
  ) -> impl Future<Output = ()> {
    let caller = Location::caller();

    self.closed = true;

    async move {
      self.session.close().await;

      let mut rest = Vec::new();

      while let Some(event) = self.receive(caller, "the session to end").await {
        rest.push(event);
      }

      assert_eq!(
        rest,
        expected.into_iter().collect::<Vec<ProviderEvent>>(),
        "{caller}: events left when the session closed",
      );
    }
  }

  #[track_caller]
  pub fn commands(&mut self, expected: &[&str]) -> impl Future<Output = ()> {
    let caller = Location::caller();

    async move {
      if expected.is_empty() {
        return;
      }

      let event = self.next(caller, "commands").await;

      let ProviderEvent::Commands { commands } = event else {
        panic!("{caller}: expected commands {expected:?}, got {event:?}");
      };

      assert_eq!(
        commands
          .iter()
          .map(|command| command.name.as_str())
          .collect::<Vec<&str>>(),
        expected,
        "{caller}: the commands offered",
      );
    }
  }

  #[must_use]
  pub fn ended(run: RunId, outcome: TurnOutcome) -> ProviderEvent {
    ProviderEvent::TurnEnded { outcome, run }
  }

  #[track_caller]
  pub fn expect(
    &mut self,
    expected: impl IntoIterator<Item = ProviderEvent>,
  ) -> impl Future<Output = ()> {
    let caller = Location::caller();

    async move {
      for (index, expected) in expected.into_iter().enumerate() {
        let actual = self.next(caller, &format!("{expected:?}")).await;

        assert_eq!(actual, expected, "{caller}: event {index}");
      }
    }
  }

  #[track_caller]
  pub fn message(&mut self, run: RunId) -> impl Future<Output = String> {
    let caller = Location::caller();

    async move {
      match self.next(caller, "a message").await {
        ProviderEvent::ItemDelta {
          event: AgentEvent::MessageChunk { text },
          run: actual,
        } if actual == run => text,
        event => {
          panic!("{caller}: expected a message of run `{run}`, got {event:?}")
        }
      }
    }
  }

  async fn next(
    &mut self,
    caller: &Location<'_>,
    expected: &str,
  ) -> ProviderEvent {
    self.receive(caller, expected).await.unwrap_or_else(|| {
      panic!("{caller}: the session closed while waiting for {expected}")
    })
  }

  #[track_caller]
  pub fn open(
    driver: &dyn Driver,
    harness: Harness,
  ) -> impl Future<Output = Self> {
    Self::open_with(driver, harness, |open| open)
  }

  #[track_caller]
  pub fn open_with(
    driver: &dyn Driver,
    harness: Harness,
    configure: impl FnOnce(OpenSession) -> OpenSession,
  ) -> impl Future<Output = Self> {
    let caller = Location::caller();

    async move {
      let dir = TempDir::new().unwrap();

      let path = Utf8PathBuf::try_from(dir.path().to_path_buf()).unwrap();

      let Opened {
        events,
        native,
        options,
        session,
      } = driver
        .open(configure(OpenSession {
          cwd: path.clone(),
          harness,
          history: None,
          log: path.join("log"),
          mcp: None,
          resume: None,
          servers: Vec::new(),
        }))
        .await
        .unwrap_or_else(|error| panic!("{caller}: {}", ErrorChain(&error)));

      Self {
        _dir: dir,
        closed: false,
        events,
        native,
        options,
        session,
      }
    }
  }

  #[track_caller]
  pub fn prompt(&self, text: &str) -> RunId {
    let run = RunId::generate();

    self.session.start_turn(TurnInput::new(run, text)).unwrap();

    run
  }

  async fn receive(
    &mut self,
    caller: &Location<'_>,
    expected: &str,
  ) -> Option<ProviderEvent> {
    tokio::time::timeout(Self::DEADLINE, self.events.recv())
      .await
      .unwrap_or_else(|_| {
        panic!("{caller}: no event came while waiting for {expected}")
      })
  }

  #[track_caller]
  pub fn refuses(&self, request: ApprovalId) -> impl Future<Output = ()> {
    let caller = Location::caller();

    async move {
      assert_eq!(
        self
          .session
          .respond(request, ApprovalResponse::Declined)
          .await
          .map_err(|error| error.to_string()),
        Err(format!("request `{request}` is not open")),
        "{caller}",
      );
    }
  }

  #[must_use]
  pub fn says(run: RunId, text: &str) -> ProviderEvent {
    ProviderEvent::ItemDelta {
      event: AgentEvent::MessageChunk { text: text.into() },
      run,
    }
  }

  #[track_caller]
  pub fn wakes(&mut self, notice: Option<&str>) -> impl Future<Output = RunId> {
    let caller = Location::caller();

    async move {
      match self.next(caller, "a turn").await {
        ProviderEvent::TurnStarted {
          notice: actual,
          run,
        } if actual.as_deref() == notice => run,
        event => {
          panic!("{caller}: expected a turn for {notice:?}, got {event:?}")
        }
      }
    }
  }
}

impl Drop for Exchange {
  fn drop(&mut self) {
    assert!(
      self.closed || std::thread::panicking(),
      "an exchange was dropped without `close`, which checks what is left",
    );
  }
}
