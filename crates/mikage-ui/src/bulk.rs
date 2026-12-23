use {super::*, component::glyph};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Bulk {
  Archive,
  Delete,
  Pin,
  Settle,
  Snooze,
  Unpin,
  Unsettle,
  Wake,
}

impl Bulk {
  const ALL: [Self; 8] = [
    Self::Archive,
    Self::Delete,
    Self::Pin,
    Self::Settle,
    Self::Snooze,
    Self::Unpin,
    Self::Unsettle,
    Self::Wake,
  ];

  const SLOTS: [(Self, Option<Self>); 5] = [
    (Self::Pin, Some(Self::Unpin)),
    (Self::Snooze, Some(Self::Wake)),
    (Self::Settle, Some(Self::Unsettle)),
    (Self::Archive, None),
    (Self::Delete, None),
  ];

  fn applies(self, s: &State, thread: ThreadId) -> bool {
    let Some(data) = s.model.threads().get(&thread) else {
      return false;
    };

    let available = |action: Action| action.available(Some(thread), s);

    match self {
      Self::Archive => available(Action::ArchiveThread) && !data.archived,
      Self::Delete => available(Action::DeleteThread),
      Self::Pin => available(Action::PinThread) && !data.pinned(),
      Self::Settle => data.is_open(),
      Self::Snooze => available(Action::Page(Page::Snooze)),
      Self::Unpin => available(Action::PinThread) && data.pinned(),
      Self::Unsettle => !data.is_open(),
      Self::Wake => available(Action::WakeThread),
    }
  }

  pub(crate) fn command(
    self,
    thread: ThreadId,
    until: Option<Timestamp>,
  ) -> Command {
    match self {
      Self::Archive => Command::ArchiveThread {
        archived: true,
        thread,
      },
      Self::Delete => Command::DeleteThread { thread },
      Self::Pin => Command::PinThread {
        pinned: true,
        thread,
      },
      Self::Settle => Command::CloseThread { thread },
      Self::Snooze => Command::SnoozeThread { thread, until },
      Self::Unpin => Command::PinThread {
        pinned: false,
        thread,
      },
      Self::Unsettle => Command::ReopenThread { thread },
      Self::Wake => Command::SnoozeThread {
        thread,
        until: None,
      },
    }
  }

  pub(crate) fn glyph(self) -> &'static Icon {
    match self {
      Self::Archive => &glyph::ARCHIVE,
      Self::Delete => &glyph::TRASH,
      Self::Pin => &glyph::PIN,
      Self::Settle => &glyph::CHECK,
      Self::Snooze => &glyph::CLOCK,
      Self::Unpin => &glyph::PIN_OFF,
      Self::Unsettle => &glyph::UNDO,
      Self::Wake => &glyph::SUN,
    }
  }

  pub(crate) fn id(self) -> &'static str {
    match self {
      Self::Archive => "archive",
      Self::Delete => "delete",
      Self::Pin => "pin",
      Self::Settle => "settle",
      Self::Snooze => "snooze",
      Self::Unpin => "unpin",
      Self::Unsettle => "unsettle",
      Self::Wake => "wake",
    }
  }

  pub(crate) fn label(self) -> &'static str {
    match self {
      Self::Archive => "Archive",
      Self::Delete => "Delete",
      Self::Pin => "Pin",
      Self::Settle => "Settle",
      Self::Snooze => "Snooze",
      Self::Unpin => "Unpin",
      Self::Unsettle => "Un-settle",
      Self::Wake => "Wake",
    }
  }

  pub(crate) fn leaves(self) -> bool {
    match self {
      Self::Archive | Self::Delete | Self::Settle => true,
      Self::Pin | Self::Snooze | Self::Unpin | Self::Unsettle | Self::Wake => {
        false
      }
    }
  }

  pub(crate) fn named(id: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|bulk| bulk.id() == id)
  }

  pub(crate) fn offers(
    s: &State,
    threads: &[ThreadId],
  ) -> Vec<(Self, Vec<ThreadId>)> {
    Self::SLOTS
      .into_iter()
      .map(|(first, second)| {
        let targets = first.targets(s, threads);

        match second.map(|second| (second, second.targets(s, threads))) {
          Some((second, others))
            if targets.is_empty() && !others.is_empty() =>
          {
            (second, others)
          }
          _ => (first, targets),
        }
      })
      .collect()
  }

  pub(crate) fn targets(
    self,
    s: &State,
    threads: &[ThreadId],
  ) -> Vec<ThreadId> {
    threads
      .iter()
      .copied()
      .filter(|thread| self.applies(s, *thread))
      .collect()
  }

  pub(crate) fn undo(self, s: &State, threads: &[ThreadId]) -> Option<Undo> {
    match self {
      Self::Archive => Some(Undo::Archived(threads.to_vec())),
      Self::Snooze => Some(Undo::Snoozed(
        threads
          .iter()
          .map(|thread| {
            (
              *thread,
              s.model.threads().get(thread).and_then(Thread::snoozed),
            )
          })
          .collect(),
      )),
      Self::Unpin => Some(Undo::Unpinned(threads.to_vec())),
      Self::Delete | Self::Pin | Self::Settle | Self::Unsettle | Self::Wake => {
        None
      }
    }
  }
}
