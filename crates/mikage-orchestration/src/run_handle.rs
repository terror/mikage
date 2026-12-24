use {super::*, std::panic::Location};

#[derive(Clone, Copy)]
pub struct RunHandle<'a> {
  fixture: &'a Fixture,
  pub id: RunId,
}

impl<'a> RunHandle<'a> {
  #[track_caller]
  pub fn asks(self) -> impl Future<Output = ApprovalId> + use<'a> {
    let pending = move |state: &State| {
      state
        .pending_approvals()
        .find(|(_, approval)| approval.run == Some(self.id))
        .map(|(id, _)| id)
    };

    let state =
      self.until("an approval", move |state| pending(state).is_some());

    async move { pending(&state.await).unwrap() }
  }

  #[track_caller]
  pub fn cancel(self) -> impl Future<Output = ()> + use<'a> {
    let caller = Location::caller();

    async move {
      self
        .fixture
        .orchestrator
        .cancel(self.id)
        .await
        .unwrap_or_else(|error| panic!("{caller}: {error}"));
    }
  }

  #[track_caller]
  pub fn cancelled(self) -> impl Future<Output = Run> + use<'a> {
    self.ends(RunState::Completed {
      stop_reason: StopReason::Cancelled,
    })
  }

  #[track_caller]
  pub fn completes(self) -> impl Future<Output = Run> + use<'a> {
    self.ends(RunState::Completed {
      stop_reason: StopReason::EndTurn,
    })
  }

  #[track_caller]
  fn ends(self, expected: RunState) -> impl Future<Output = Run> + use<'a> {
    self.fixture.expect(self.id, &expected);

    let state = self.until(format!("{expected:?}"), move |state| {
      state.runs()[&self.id].state == expected
    });

    async move { state.await.runs()[&self.id].clone() }
  }

  #[track_caller]
  pub fn fails(self, message: &str) -> impl Future<Output = Run> + use<'a> {
    self.ends(RunState::Failed {
      message: message.into(),
    })
  }

  #[track_caller]
  pub fn is(self, expected: &RunState) {
    self.fixture.expect(self.id, expected);

    let run = self.run();

    assert_eq!(run.state, *expected, "run `{}`", run.prompt);
  }

  #[track_caller]
  pub fn limits(
    self,
    message: &str,
    resets: Option<Timestamp>,
  ) -> impl Future<Output = Run> + use<'a> {
    self.ends(RunState::Limited {
      message: message.into(),
      resets,
    })
  }

  pub(crate) fn new(fixture: &'a Fixture, id: RunId) -> Self {
    Self { fixture, id }
  }

  #[must_use]
  pub fn run(self) -> Run {
    self.fixture.state().runs()[&self.id].clone()
  }

  fn said(run: &Run) -> String {
    run
      .transcript
      .items()
      .iter()
      .filter_map(|item| match item {
        Item::Message { text } => Some(text.as_str()),
        Item::Compaction { .. }
        | Item::Plan { .. }
        | Item::Retry(_)
        | Item::Thought { .. }
        | Item::ToolCall { .. } => None,
      })
      .collect::<String>()
  }

  #[track_caller]
  pub fn says(self, expected: &str) -> impl Future<Output = Run> + use<'a> {
    let expected = expected.to_owned();

    let state = self.until(format!("{expected:?}"), move |state| {
      Self::said(&state.runs()[&self.id]) == expected
    });

    async move { state.await.runs()[&self.id].clone() }
  }

  #[track_caller]
  pub fn session(self) -> SessionId {
    self.run().session.unwrap()
  }

  #[track_caller]
  pub fn starts(self) -> impl Future<Output = Run> + use<'a> {
    let state = self.until("the start of its turn", move |state| {
      state.runs()[&self.id].state == RunState::Running
    });

    async move { state.await.runs()[&self.id].clone() }
  }

  #[track_caller]
  fn until<T: fmt::Display + 'a>(
    self,
    expected: T,
    reached: impl Fn(&State) -> bool + 'a,
  ) -> impl Future<Output = State> {
    let caller = Location::caller();

    async move {
      let state = self
        .fixture
        .until(|state| {
          reached(state) || !state.runs()[&self.id].state.is_active()
        })
        .await
        .unwrap_or_else(|state| state);

      let run = &state.runs()[&self.id];

      assert!(
        reached(&state),
        "{caller}: run `{}` did not reach {expected}: it is {:?} and said {:?}",
        run.prompt,
        run.state,
        Self::said(run),
      );

      state
    }
  }

  #[track_caller]
  pub fn view(self) {
    self
      .fixture
      .orchestrator
      .decide(&Command::ViewThread {
        run: self.id,
        thread: self.run().thread,
      })
      .unwrap();
  }
}
