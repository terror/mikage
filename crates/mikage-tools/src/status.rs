use super::*;

#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Status {
  Closed,
  Failed,
  Idle,
  Limited,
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
      Progress::Limited => Self::Limited,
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
    mikage_protocol::{Event, History},
  };

  #[test]
  fn of() {
    #[track_caller]
    fn case(history: &History, expected: Status) {
      assert_eq!(Status::of(history.state(), history.thread), expected);
    }

    let history = History::default().adds("foo");

    case(&history, Status::Idle);

    let history = history
      .event(|history| Event::QueuePaused {
        thread: history.thread,
      })
      .queues("foo");

    case(&history, Status::Paused);

    let history = history.event(|history| Event::WorktreeFailed {
      message: "foo".into(),
      thread: history.thread,
    });

    case(&history, Status::Failed);

    case(&history.session().starts().asks(), Status::Waiting);
  }
}
