use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Status {
  Failed,
  Idle,
  NeedsYou,
  Stopped,
  Unknown,
  Unread,
  Working,
}

impl Status {
  fn of(s: &State, thread: ThreadId, unseen: bool) -> Self {
    if s.pending(thread).is_some() {
      return Self::NeedsYou;
    }

    let Some((_, last)) = s.model.last_run(thread) else {
      return Self::Idle;
    };

    match last.state {
      RunState::Queued | RunState::Running if s.offline() => Self::Unknown,
      RunState::Queued if s.paused(thread) => Self::Stopped,
      RunState::Queued | RunState::Running => Self::Working,
      _ if !unseen => Self::Idle,
      RunState::Cancelled
      | RunState::Completed {
        stop_reason: StopReason::Cancelled,
      } => Self::Stopped,
      RunState::Completed { .. } => Self::Unread,
      RunState::Failed { .. } => Self::Failed,
    }
  }

  pub(crate) fn of_thread(s: &State, thread: ThreadId) -> Self {
    Self::of(s, thread, s.model.unread(thread).is_some())
  }

  pub(crate) fn rank(self) -> u8 {
    match self {
      Self::NeedsYou => 0,
      Self::Working => 1,
      Self::Failed => 2,
      Self::Unread => 3,
      Self::Stopped => 4,
      Self::Unknown => 5,
      Self::Idle => 6,
    }
  }

  pub(crate) fn word(self) -> &'static str {
    match self {
      Self::Failed => "Failed",
      Self::Idle => "",
      Self::NeedsYou => "Waiting for you",
      Self::Stopped => "Stopped",
      Self::Unknown => "Offline",
      Self::Unread => "New answer",
      Self::Working => "Working",
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn of_thread() {
    let mut state = State::new();

    let project = ProjectId::generate();

    let thread = ThreadId::generate();

    let session = SessionId::generate();

    let run = RunId::generate();

    let approval = ApprovalId::generate();

    let apply = |state: &mut State, event: Event| {
      state.model.apply(&event).unwrap();
      Status::of_thread(state, thread)
    };

    apply(
      &mut state,
      Event::ProjectCreated {
        id: project,
        name: "foo".into(),
        root: "/foo".into(),
      },
    );

    assert_eq!(
      apply(
        &mut state,
        Event::ThreadCreated {
          id: thread,
          parent: None,
          pending: false,
          project,
          title: "bar".into(),
          worktree: "/bar".into(),
        },
      ),
      Status::Idle,
    );

    apply(
      &mut state,
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: "baz".parse().unwrap(),
        id: session,
        native: None,
        thread,
      },
    );

    assert_eq!(
      apply(
        &mut state,
        Event::RunStarted {
          id: run,
          prompt: "qux".into(),
          session,
        },
      ),
      Status::Working,
    );

    assert_eq!(
      apply(
        &mut state,
        Event::ApprovalRequested {
          detail: ToolDetail::default(),
          id: approval,
          input: false,
          options: Vec::new(),
          session,
          title: "quux".into(),
        },
      ),
      Status::NeedsYou,
    );

    assert_eq!(
      apply(
        &mut state,
        Event::ApprovalResolved {
          id: approval,
          response: ApprovalResponse::Declined,
        },
      ),
      Status::Working,
    );

    state.connection = Connection::Offline;

    assert_eq!(Status::of_thread(&state, thread), Status::Unknown);

    state.connection = Connection::Pending;

    assert_eq!(
      apply(
        &mut state,
        Event::RunFailed {
          id: run,
          message: "foo".into(),
          transcript: Transcript::default(),
        },
      ),
      Status::Failed,
    );

    assert_eq!(
      apply(&mut state, Event::ThreadViewed { run, thread }),
      Status::Idle,
    );

    assert_eq!(
      apply(
        &mut state,
        Event::RunQueued {
          attachments: Vec::new(),
          id: RunId::generate(),
          origin: Origin::User,
          prompt: "foo".into(),
          steer: false,
          thread,
        },
      ),
      Status::Working,
    );

    assert_eq!(
      apply(&mut state, Event::QueuePaused { thread }),
      Status::Stopped,
    );
  }

  #[test]
  fn rank() {
    let mut statuses = [
      Status::Idle,
      Status::Stopped,
      Status::Unread,
      Status::Failed,
      Status::Working,
      Status::NeedsYou,
    ];

    statuses.sort_by_key(|status| status.rank());

    assert_eq!(
      statuses,
      [
        Status::NeedsYou,
        Status::Working,
        Status::Failed,
        Status::Unread,
        Status::Stopped,
        Status::Idle,
      ],
    );
  }
}
