use {super::*, component::glyph};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Bulk {
  Archive,
  Delete,
  Pin,
  Settle,
  Snooze,
  Unarchive,
  Unpin,
  Unsettle,
  Wake,
}

impl Bulk {
  const ALL: [Self; 9] = all![
    Self::Archive,
    Self::Delete,
    Self::Pin,
    Self::Settle,
    Self::Snooze,
    Self::Unarchive,
    Self::Unpin,
    Self::Unsettle,
    Self::Wake,
  ];

  const SLOTS: [(Self, Option<Self>); 5] = [
    (Self::Pin, Some(Self::Unpin)),
    (Self::Snooze, Some(Self::Wake)),
    (Self::Settle, Some(Self::Unsettle)),
    (Self::Archive, Some(Self::Unarchive)),
    (Self::Delete, None),
  ];

  pub(crate) fn action(self) -> Action {
    match self {
      Self::Archive | Self::Unarchive => Action::ArchiveThread,
      Self::Delete => Action::DeleteThread,
      Self::Pin | Self::Unpin => Action::PinThread,
      Self::Settle | Self::Unsettle => Action::SettleThread,
      Self::Snooze => Action::Page(Page::Snooze),
      Self::Wake => Action::WakeThread,
    }
  }

  fn applies(
    self,
    s: &State,
    thread: ThreadId,
    until: Option<Timestamp>,
  ) -> bool {
    let Some(data) = s.model.threads().get(&thread) else {
      return false;
    };

    let available = self.action().available(Some(thread), s);

    match (self, until) {
      (Self::Archive, _) => available && !data.archived,
      (Self::Delete | Self::Wake, _) | (Self::Snooze, None) => available,
      (Self::Pin, _) => available && !data.pinned(),
      (Self::Settle, _) => available && data.is_open(),
      (Self::Snooze, Some(until)) => data.snoozed() != Some(until),
      (Self::Unarchive, _) => available && data.archived,
      (Self::Unpin, _) => available && data.pinned(),
      (Self::Unsettle, _) => available && !data.is_open(),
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
      Self::Unarchive => Command::ArchiveThread {
        archived: false,
        thread,
      },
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

  pub(crate) fn disposal(self) -> bool {
    match self {
      Self::Archive | Self::Delete | Self::Unarchive => true,
      Self::Pin
      | Self::Settle
      | Self::Snooze
      | Self::Unpin
      | Self::Unsettle
      | Self::Wake => false,
    }
  }

  pub(crate) fn glyph(self) -> &'static Icon {
    match self {
      Self::Archive => &glyph::ARCHIVE,
      Self::Delete => &glyph::TRASH,
      Self::Pin => &glyph::PIN,
      Self::Settle => &glyph::CHECK,
      Self::Snooze => &glyph::CLOCK,
      Self::Unarchive => &glyph::ARCHIVE_RESTORE,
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
      Self::Unarchive => "unarchive",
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
      Self::Unarchive => "Unarchive",
      Self::Unpin => "Unpin",
      Self::Unsettle => "Un-settle",
      Self::Wake => "Wake",
    }
  }

  pub(crate) fn leaves(self) -> bool {
    match self {
      Self::Archive | Self::Delete | Self::Settle => true,
      Self::Pin
      | Self::Snooze
      | Self::Unarchive
      | Self::Unpin
      | Self::Unsettle
      | Self::Wake => false,
    }
  }

  pub(crate) fn named(id: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|bulk| bulk.id() == id)
  }

  pub(crate) fn of(
    action: Action,
    s: &State,
    thread: ThreadId,
  ) -> Option<Self> {
    Self::ALL
      .into_iter()
      .find(|bulk| bulk.action() == action && bulk.applies(s, thread, None))
  }

  pub(crate) fn offers(
    s: &State,
    threads: &[ThreadId],
  ) -> Vec<(Self, Vec<ThreadId>)> {
    Self::SLOTS
      .into_iter()
      .map(|(first, second)| {
        let targets = first.targets(s, threads, None);

        match second.map(|second| (second, second.targets(s, threads, None))) {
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
    until: Option<Timestamp>,
  ) -> Vec<ThreadId> {
    threads
      .iter()
      .copied()
      .filter(|thread| self.applies(s, *thread, until))
      .collect()
  }

  pub(crate) fn title(self, place: Place) -> String {
    match (place, self) {
      (Place::Header, Self::Delete) => self.label().into(),
      (Place::Header, _) => format!("{} thread", self.label()),
      (Place::Sidebar, Self::Delete) => format!("{}\u{2026}", self.label()),
      (Place::Sidebar, _) => self.label().into(),
    }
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
      Self::Delete
      | Self::Pin
      | Self::Settle
      | Self::Unarchive
      | Self::Unsettle
      | Self::Wake => None,
    }
  }
}
