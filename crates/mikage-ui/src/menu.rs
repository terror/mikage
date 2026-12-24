use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Menu {
  App,
  File,
  Help,
  Thread,
  View,
}

impl Menu {
  pub(crate) const ALL: [Self; 5] =
    all![Self::App, Self::File, Self::View, Self::Thread, Self::Help];

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::App => "mikage",
      Self::File => "File",
      Self::Help => "Help",
      Self::Thread => "Thread",
      Self::View => "View",
    }
  }

  pub(crate) fn place(self, item: MenuItem<State>) -> MenuItem<State> {
    match self {
      Self::App => item,
      Self::File | Self::Help | Self::Thread | Self::View => {
        item.menu(self.name())
      }
    }
  }
}
