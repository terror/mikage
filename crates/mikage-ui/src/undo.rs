use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Undo {
  Archived(Vec<ThreadId>),
  Snoozed(Vec<(ThreadId, Option<Timestamp>)>),
  Unpinned(Vec<ThreadId>),
}

impl Undo {
  pub(crate) const DURATION: i64 = 5_000;

  pub(crate) fn commands(&self) -> Vec<Command> {
    match self {
      Self::Archived(threads) => threads
        .iter()
        .map(|thread| Command::ArchiveThread {
          archived: false,
          thread: *thread,
        })
        .collect(),
      Self::Snoozed(threads) => threads
        .iter()
        .map(|(thread, previous)| Command::SnoozeThread {
          thread: *thread,
          until: *previous,
        })
        .collect(),
      Self::Unpinned(threads) => threads
        .iter()
        .map(|thread| Command::PinThread {
          pinned: true,
          thread: *thread,
        })
        .collect(),
    }
  }

  fn count(&self) -> usize {
    match self {
      Self::Archived(threads) | Self::Unpinned(threads) => threads.len(),
      Self::Snoozed(threads) => threads.len(),
    }
  }

  pub(crate) fn notice(&self) -> String {
    let word = match self {
      Self::Archived(_) => "Archived",
      Self::Snoozed(_) => "Snoozed",
      Self::Unpinned(_) => "Unpinned",
    };

    match self.count() {
      1 => format!("{word},"),
      count => format!("{word} {count},"),
    }
  }

  pub(crate) fn without(self, thread: ThreadId) -> Option<Self> {
    let undo = match self {
      Self::Archived(threads) => Self::Archived(
        threads
          .into_iter()
          .filter(|other| *other != thread)
          .collect(),
      ),
      Self::Snoozed(threads) => Self::Snoozed(
        threads
          .into_iter()
          .filter(|(other, _)| *other != thread)
          .collect(),
      ),
      Self::Unpinned(threads) => Self::Unpinned(
        threads
          .into_iter()
          .filter(|other| *other != thread)
          .collect(),
      ),
    };

    (undo.count() > 0).then_some(undo)
  }
}
