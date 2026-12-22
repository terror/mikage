use super::*;

#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Status {
  Closed,
  Failed,
  Idle,
  Paused,
  Stopped,
  Waiting,
  Working,
}

impl Status {
  pub(crate) fn of(state: &State, thread: ThreadId) -> Self {
    if state
      .threads()
      .get(&thread)
      .is_none_or(|thread| !thread.is_open())
    {
      return Self::Closed;
    }

    match state.progress(thread) {
      Progress::Done | Progress::Idle => Self::Idle,
      Progress::Failed => Self::Failed,
      Progress::Paused => Self::Paused,
      Progress::Stopped => Self::Stopped,
      Progress::Waiting => Self::Waiting,
      Progress::Working => Self::Working,
    }
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    mikage_protocol::{ApprovalId, Capabilities, Event, Origin, ToolDetail},
  };

  #[test]
  fn of() {
    let (project, thread, session) = (
      ProjectId::generate(),
      ThreadId::generate(),
      SessionId::generate(),
    );

    let mut state = State::default();

    let mut case = |events: &[Event], expected: Status| {
      for event in events {
        state.apply(event).unwrap();
      }

      assert_eq!(Status::of(&state, thread), expected);
    };

    case(
      &[
        Event::ProjectCreated {
          id: project,
          name: "foo".into(),
          root: "/foo".into(),
        },
        Event::ThreadCreated {
          id: thread,
          parent: None,
          pending: true,
          project,
          title: "foo".into(),
          worktree: "/foo".into(),
        },
      ],
      Status::Idle,
    );

    case(
      &[
        Event::QueuePaused { thread },
        Event::RunQueued {
          attachments: Vec::new(),
          id: RunId::generate(),
          origin: Origin::User,
          prompt: "foo".into(),
          steer: false,
          thread,
        },
      ],
      Status::Paused,
    );

    case(
      &[Event::WorktreeFailed {
        message: "foo".into(),
        thread,
      }],
      Status::Failed,
    );

    case(
      &[
        Event::SessionStarted {
          capabilities: Capabilities::default(),
          harness: "foo".parse().unwrap(),
          id: session,
          native: None,
          thread,
        },
        Event::RunStarted {
          id: RunId::generate(),
          prompt: "foo".into(),
          session,
        },
        Event::ApprovalRequested {
          detail: ToolDetail::default(),
          id: ApprovalId::generate(),
          input: false,
          options: Vec::new(),
          session,
          title: "foo".into(),
        },
      ],
      Status::Waiting,
    );
  }
}
