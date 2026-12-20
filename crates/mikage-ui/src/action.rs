use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Action {
  CopyThread,
  NewThread,
  OpenFolder,
  Retry,
  Review,
  SettleThread,
  ToggleDetails,
  ToggleInspector,
  ToggleSidebar,
}

impl Action {
  pub(crate) const ALL: [Self; 9] = [
    Self::NewThread,
    Self::OpenFolder,
    Self::Review,
    Self::Retry,
    Self::CopyThread,
    Self::SettleThread,
    Self::ToggleDetails,
    Self::ToggleInspector,
    Self::ToggleSidebar,
  ];

  pub(crate) fn available(self, s: &State) -> bool {
    match self {
      Self::CopyThread | Self::ToggleDetails | Self::ToggleInspector => {
        s.thread().is_some()
      }
      Self::NewThread => s.project().is_some(),
      Self::OpenFolder | Self::ToggleSidebar => true,
      Self::Retry => s.failed().is_some(),
      Self::Review => s.projects().into_iter().any(|project| {
        s.threads(project)
          .into_iter()
          .any(|(_, status)| status == Status::NeedsYou)
      }),
      Self::SettleThread => s.thread().is_some_and(|thread| {
        s.model
          .threads()
          .get(&thread)
          .is_some_and(|thread| thread.state != ThreadState::Closed)
      }),
    }
  }

  pub(crate) fn glyph(self) -> &'static Icon {
    match self {
      Self::CopyThread => &component::glyph::FILE,
      Self::NewThread => &component::glyph::COMPOSE,
      Self::OpenFolder => &component::glyph::FOLDER,
      Self::Retry => &component::glyph::ARROW_UP,
      Self::Review => &component::glyph::EYE,
      Self::SettleThread => &component::glyph::CHECK,
      Self::ToggleDetails => &component::glyph::DETAILS,
      Self::ToggleInspector => &component::glyph::PANEL,
      Self::ToggleSidebar => &component::glyph::SIDEBAR,
    }
  }

  pub(crate) fn keys(self) -> &'static [&'static str] {
    match self {
      Self::CopyThread => &["⇧", "⌘", "C"],
      Self::NewThread => &["⌘", "N"],
      Self::OpenFolder => &["⌘", "O"],
      Self::Retry => &["⌘", "R"],
      Self::Review => &["⇧", "⌘", "A"],
      Self::SettleThread => &["⇧", "⌘", "S"],
      Self::ToggleDetails => &[],
      Self::ToggleInspector => &["⌘", "D"],
      Self::ToggleSidebar => &["⌘", "B"],
    }
  }

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::CopyThread => "Copy thread",
      Self::NewThread => "New thread",
      Self::OpenFolder => "Add project",
      Self::Retry => "Retry failed run",
      Self::Review => "Go to what needs you",
      Self::SettleThread => "Settle thread",
      Self::ToggleDetails => "Toggle thread details",
      Self::ToggleInspector => "Toggle diff panel",
      Self::ToggleSidebar => "Toggle sidebar",
    }
  }

  pub(crate) fn perform(self, s: &mut State, tx: &mut Tx) -> bool {
    match self {
      Self::CopyThread => s.thread().is_some_and(|thread| {
        tx.copy(s.markdown(thread));
        true
      }),
      Self::NewThread => s.project().is_some_and(|project| {
        s.select(Selection::Project(project));
        true
      }),
      Self::OpenFolder => {
        State::browse(tx);
        true
      }
      Self::Retry => s.failed().is_some_and(|run| {
        s.retry(run);
        true
      }),
      Self::Review => s.attend(),
      Self::SettleThread => {
        if !self.available(s) {
          return false;
        }
        s.thread().is_some_and(|thread| {
          s.close(thread);
          true
        })
      }
      Self::ToggleDetails => {
        if s.thread().is_none() {
          return false;
        }
        s.details = s.details.toggle();
        true
      }
      Self::ToggleInspector => {
        if s.thread().is_none() {
          return false;
        }
        s.inspector = s.inspector.toggle();
        true
      }
      Self::ToggleSidebar => {
        s.sidebar = s.sidebar.toggle();
        true
      }
    }
  }
}
