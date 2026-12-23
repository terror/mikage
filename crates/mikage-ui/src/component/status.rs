use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Status {
  Failed,
  Idle,
  Limited,
  NeedsYou,
  Stopped,
  Unknown,
  Unread,
  Working,
}

impl Status {
  fn of(s: &State, thread: ThreadId, unseen: bool) -> Self {
    match s.model.progress(thread) {
      Progress::Done | Progress::Failed | Progress::Stopped if !unseen => {
        Self::Idle
      }
      Progress::Paused | Progress::Working if s.offline() => Self::Unknown,
      Progress::Done => Self::Unread,
      Progress::Failed => Self::Failed,
      Progress::Idle => Self::Idle,
      Progress::Limited => Self::Limited,
      Progress::Paused | Progress::Stopped => Self::Stopped,
      Progress::Waiting => Self::NeedsYou,
      Progress::Working => Self::Working,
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
      Self::Limited => 3,
      Self::Unread => 4,
      Self::Stopped => 5,
      Self::Unknown => 6,
      Self::Idle => 7,
    }
  }

  pub(crate) fn word(self) -> &'static str {
    match self {
      Self::Failed => "Failed",
      Self::Idle => "",
      Self::Limited => "Limited",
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
        since: None,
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

    state.connection = Connection::Offline {
      notice: Visibility::Shown,
      reason: Reason::Lost,
    };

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
          fresh: false,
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

    let run = RunId::generate();

    apply(
      &mut state,
      Event::RunStarted {
        id: run,
        prompt: "foo".into(),
        session,
      },
    );

    apply(
      &mut state,
      Event::RunLimited {
        id: run,
        message: "foo".into(),
        resets: None,
        transcript: Transcript::default(),
      },
    );

    assert_eq!(
      apply(&mut state, Event::ThreadViewed { run, thread }),
      Status::Limited,
    );
  }

  #[test]
  fn rank() {
    let mut statuses = [
      Status::Idle,
      Status::Stopped,
      Status::Unread,
      Status::Limited,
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
        Status::Limited,
        Status::Unread,
        Status::Stopped,
        Status::Idle,
      ],
    );
  }
}
