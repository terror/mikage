use {super::*, std::panic::Location};

#[must_use]
pub struct PromptBuilder<'a> {
  fixture: &'a Fixture,
  harness: Option<&'a str>,
  interrupt: bool,
  text: String,
  thread: ThreadId,
}

impl<'a> PromptBuilder<'a> {
  #[track_caller]
  pub fn harness(self, harness: &'a str) -> Self {
    assert_eq!(self.harness, None, "the harness is already set");

    Self {
      harness: Some(harness),
      ..self
    }
  }

  #[track_caller]
  pub fn interrupt(self) -> Self {
    assert!(!self.interrupt, "the prompt already interrupts");

    Self {
      interrupt: true,
      ..self
    }
  }

  pub(crate) fn new(
    fixture: &'a Fixture,
    thread: ThreadId,
    text: &str,
  ) -> Self {
    Self {
      fixture,
      harness: None,
      interrupt: false,
      text: text.into(),
      thread,
    }
  }

  #[track_caller]
  pub fn send(self) -> impl Future<Output = RunHandle<'a>> + use<'a> {
    let caller = Location::caller();

    async move {
      let run = self
        .fixture
        .orchestrator
        .send(
          CommandId::generate(),
          self.thread,
          self.harness.unwrap_or("foo").parse().unwrap(),
          self.text,
          Vec::new(),
          self.interrupt,
        )
        .await
        .unwrap_or_else(|error| panic!("{caller}: {error}"));

      self.fixture.run(run)
    }
  }
}
