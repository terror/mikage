use super::*;

#[derive(Clone, Debug)]
#[must_use]
pub struct History {
  pub approval: ApprovalId,
  pub automation: AutomationId,
  pub project: ProjectId,
  pub run: RunId,
  pub session: SessionId,
  state: State,
  pub task: TaskId,
  pub thread: ThreadId,
}

impl History {
  #[track_caller]
  pub fn adds(self, title: &str) -> Self {
    self.creates(None, true, title)
  }

  #[track_caller]
  pub fn asks(self) -> Self {
    let approval = ApprovalId::generate();

    Self { approval, ..self }.event(|history| Event::ApprovalRequested {
      detail: ToolDetail::default(),
      id: approval,
      input: false,
      options: vec![ApprovalOption {
        id: "foo".into(),
        kind: ApprovalOptionKind::AllowOnce,
        name: "bar".into(),
      }],
      session: history.session,
      title: "foo".into(),
    })
  }

  #[track_caller]
  pub fn automates(self, title: &str) -> Self {
    let automation = AutomationId::generate();

    Self { automation, ..self }.event(|history| Event::AutomationCreated {
      id: automation,
      next: Some(Timestamp::from(0)),
      spec: history.spec(title),
      thread: None,
    })
  }

  #[track_caller]
  pub fn child(self, title: &str) -> Self {
    let parent = self.thread;

    self.creates(Some(parent), false, title)
  }

  #[track_caller]
  pub fn completes(self, text: &str) -> Self {
    self.event(|history| Event::RunCompleted {
      id: history.run,
      stop_reason: StopReason::EndTurn,
      transcript: vec![Item::Message { text: text.into() }].into(),
    })
  }

  #[track_caller]
  fn creates(
    self,
    parent: Option<ThreadId>,
    pending: bool,
    title: &str,
  ) -> Self {
    let thread = ThreadId::generate();

    Self { thread, ..self }.event(|history| Event::ThreadCreated {
      id: thread,
      parent,
      pending,
      project: history.project,
      title: title.into(),
      worktree: format!("/{thread}").into(),
    })
  }

  #[track_caller]
  pub fn delegates(self, title: &str, prompt: &str) -> Self {
    let (parent, run, task) =
      (self.thread, RunId::generate(), TaskId::generate());

    Self {
      run,
      task,
      ..self.child(title)
    }
    .event(|history| Event::RunQueued {
      attachments: Vec::new(),
      id: run,
      origin: Origin::Task { task },
      prompt: prompt.into(),
      steer: false,
      thread: history.thread,
    })
    .event(|history| Event::TaskCreated {
      child: history.thread,
      id: task,
      parent,
      parent_run: None,
      run,
      title: title.into(),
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
  pub fn project(self, name: &str) -> Self {
    let project = ProjectId::generate();

    Self { project, ..self }.event(|_| Event::ProjectCreated {
      id: project,
      name: name.into(),
      root: format!("/{name}").into(),
    })
  }

  #[track_caller]
  pub fn queues(self, prompt: &str) -> Self {
    let run = RunId::generate();

    Self { run, ..self }.event(|history| Event::RunQueued {
      attachments: Vec::new(),
      id: run,
      origin: Origin::User,
      prompt: prompt.into(),
      steer: false,
      thread: history.thread,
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
    self.queues(prompt).starts()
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

  pub fn spec(&self, title: &str) -> AutomationSpec {
    AutomationSpec {
      config: BTreeMap::new(),
      harness: "foo".parse().unwrap(),
      project: self.project,
      prompt: "bar".into(),
      schedule: Schedule::Once {
        at: Timestamp::from(0),
      },
      title: title.into(),
    }
  }

  #[track_caller]
  pub fn starts(self) -> Self {
    self.event(|history| Event::RunStarted {
      id: history.run,
      prompt: history.state.runs()[&history.run].prompt.clone(),
      session: history.session,
    })
  }

  pub fn state(&self) -> &State {
    &self.state
  }

  #[track_caller]
  pub fn thread(self, title: &str) -> Self {
    self.creates(None, false, title)
  }
}

impl Default for History {
  fn default() -> Self {
    Self {
      approval: ApprovalId::generate(),
      automation: AutomationId::generate(),
      project: ProjectId::generate(),
      run: RunId::generate(),
      session: SessionId::generate(),
      state: State::default(),
      task: TaskId::generate(),
      thread: ThreadId::generate(),
    }
    .project("foo")
  }
}
