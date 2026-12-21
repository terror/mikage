use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Pane {
  Appearance,
  Archive,
  General,
  Keybindings,
  Providers,
  Threads,
}

impl Pane {
  pub(crate) const ALL: [Self; 6] = [
    Self::General,
    Self::Appearance,
    Self::Keybindings,
    Self::Providers,
    Self::Threads,
    Self::Archive,
  ];

  pub(crate) fn glyph(self) -> &'static Icon {
    match self {
      Self::Appearance => &component::glyph::PALETTE,
      Self::Archive => &component::glyph::ARCHIVE,
      Self::General => &component::glyph::SLIDERS,
      Self::Keybindings => &component::glyph::KEYBOARD,
      Self::Providers => &component::glyph::TERMINAL_SQUARE,
      Self::Threads => &component::glyph::COMPOSE,
    }
  }

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Appearance => "Appearance",
      Self::Archive => "Archive",
      Self::General => "General",
      Self::Keybindings => "Keybindings",
      Self::Providers => "Providers",
      Self::Threads => "Threads",
    }
  }

  pub(crate) fn setting(self) -> &'static str {
    match self {
      Self::Appearance => "Color scheme",
      Self::Archive => "Archived threads",
      Self::General => "Editor",
      Self::Keybindings => "Keyboard shortcuts",
      Self::Providers => "Coding agents",
      Self::Threads => "New threads",
    }
  }
}
