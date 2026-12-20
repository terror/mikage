use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Undo {
  Archived(ThreadId),
  Snoozed {
    previous: Option<Timestamp>,
    thread: ThreadId,
  },
  Unpinned(ThreadId),
}

impl Undo {
  pub(crate) const DURATION: i64 = 5_000;

  pub(crate) fn notice(self) -> &'static str {
    match self {
      Self::Archived(_) => "Archived,",
      Self::Snoozed { .. } => "Snoozed,",
      Self::Unpinned(_) => "Unpinned,",
    }
  }

  pub(crate) fn request(self) -> Request {
    match self {
      Self::Archived(thread) => Request::Archive {
        archived: false,
        thread,
      },
      Self::Snoozed { previous, thread } => Request::Snooze {
        thread,
        until: previous,
      },
      Self::Unpinned(thread) => Request::Pin {
        pinned: true,
        thread,
      },
    }
  }
}
