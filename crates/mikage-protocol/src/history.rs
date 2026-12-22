use super::*;

#[derive(Clone, Debug)]
#[must_use]
pub struct History {
  pub project: ProjectId,
  pub run: RunId,
  pub session: SessionId,
  state: State,
  pub thread: ThreadId,
}

impl History {
  #[track_caller]
  pub fn completes(self, text: &str) -> Self {
    self.event(|history| Event::RunCompleted {
      id: history.run,
      stop_reason: StopReason::EndTurn,
      transcript: vec![Item::Message { text: text.into() }].into(),
    })
  }

  #[track_caller]
  pub fn event(mut self, event: impl FnOnce(&Self) -> Event) -> Self {
    let event = event(&self);

    if let Err(error) = self.state.apply(&event) {
      panic!("the log rejects {event:?}: {error}");
    }

    if let Err(error) = self.state.check() {
      panic!("the server never writes {event:?} here: {error}");
    }

    self
  }

  #[track_caller]
  pub fn fails(self, message: &str, text: &str) -> Self {
    self.event(|history| Event::RunFailed {
      id: history.run,
      message: message.into(),
      transcript: vec![Item::Message { text: text.into() }].into(),
    })
  }

  #[track_caller]
  pub fn rejects(
    self,
    event: impl FnOnce(&Self) -> Event,
    expected: &str,
  ) -> Self {
    let event = event(&self);

    let mut state = self.state.clone();

    assert_eq!(
      state.apply(&event).map_err(|error| error.to_string()),
      Err(expected.into()),
      "{event:?}",
    );

    assert_eq!(
      state, self.state,
      "the rejected {event:?} changed the state"
    );

    self
  }

  #[track_caller]
  pub fn runs(self, prompt: &str) -> Self {
    let run = RunId::generate();

    Self { run, ..self }
      .event(|history| Event::RunQueued {
        attachments: Vec::new(),
        id: run,
        origin: Origin::User,
        prompt: prompt.into(),
        steer: false,
        thread: history.thread,
      })
      .event(|history| Event::RunStarted {
        id: run,
        prompt: prompt.into(),
        session: history.session,
      })
  }

  #[track_caller]
  pub fn session(self) -> Self {
    let session = SessionId::generate();

    Self { session, ..self }.event(|history| Event::SessionStarted {
      capabilities: Capabilities::default(),
      harness: "foo".parse().unwrap(),
      id: session,
      native: None,
      thread: history.thread,
    })
  }

  pub fn state(&self) -> &State {
    &self.state
  }

  #[track_caller]
  pub fn thread(self, title: &str) -> Self {
    let thread = ThreadId::generate();

    Self { thread, ..self }.event(|history| Event::ThreadCreated {
      id: thread,
      parent: None,
      pending: false,
      project: history.project,
      title: title.into(),
      worktree: format!("/{thread}").into(),
    })
  }
}

impl Default for History {
  fn default() -> Self {
    Self {
      project: ProjectId::generate(),
      run: RunId::generate(),
      session: SessionId::generate(),
      state: State::default(),
      thread: ThreadId::generate(),
    }
    .event(|history| Event::ProjectCreated {
      id: history.project,
      name: "foo".into(),
      root: "/foo".into(),
    })
  }
}
