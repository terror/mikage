use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Action {
  NewThread,
  OpenFolder,
  Retry,
  Review,
  ToggleInspector,
  ToggleSidebar,
}

impl Action {
  pub(crate) const ALL: [Self; 6] = [
    Self::NewThread,
    Self::Review,
    Self::Retry,
    Self::OpenFolder,
    Self::ToggleInspector,
    Self::ToggleSidebar,
  ];

  pub(crate) fn available(self, s: &State) -> bool {
    match self {
      Self::NewThread => s.project().is_some(),
      Self::OpenFolder | Self::ToggleSidebar => true,
      Self::Retry => s.failed().is_some(),
      Self::Review => s.projects().into_iter().any(|project| {
        s.threads(project)
          .into_iter()
          .any(|(_, status)| status == Status::NeedsYou)
      }),
      Self::ToggleInspector => s.thread().is_some(),
    }
  }

  pub(crate) fn keys(self) -> &'static [&'static str] {
    match self {
      Self::NewThread => &["⌘", "N"],
      Self::OpenFolder => &["⌘", "O"],
      Self::Retry => &["⌘", "R"],
      Self::Review => &["⌘", "⇧", "A"],
      Self::ToggleInspector => &["⌘", "D"],
      Self::ToggleSidebar => &["⌘", "B"],
    }
  }

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::NewThread => "New thread",
      Self::OpenFolder => "Open folder…",
      Self::Retry => "Retry failed run",
      Self::Review => "Go to what needs you",
      Self::ToggleInspector => "Toggle diff inspector",
      Self::ToggleSidebar => "Toggle sidebar",
    }
  }

  pub(crate) fn perform(self, s: &mut State, tx: &mut Tx) -> bool {
    match self {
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
