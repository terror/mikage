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

  pub(crate) fn command(self) -> Command {
    match self {
      Self::Archived(thread) => Command::ArchiveThread {
        archived: false,
        thread,
      },
      Self::Snoozed { previous, thread } => Command::SnoozeThread {
        thread,
        until: previous,
      },
      Self::Unpinned(thread) => Command::PinThread {
        pinned: true,
        thread,
      },
    }
  }

  pub(crate) fn notice(self) -> &'static str {
    match self {
      Self::Archived(_) => "Archived,",
      Self::Snoozed { .. } => "Snoozed,",
      Self::Unpinned(_) => "Unpinned,",
    }
  }

  pub(crate) fn thread(self) -> ThreadId {
    match self {
      Self::Archived(thread)
      | Self::Snoozed { thread, .. }
      | Self::Unpinned(thread) => thread,
    }
  }
}
