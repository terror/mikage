use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Pane {
  About,
  Appearance,
  Archive,
  General,
  Keybindings,
  Providers,
  Threads,
  Tools,
  Worktrees,
}

impl Pane {
  pub(crate) const ALL: [Self; 9] = all![
    Self::General,
    Self::Appearance,
    Self::Keybindings,
    Self::Providers,
    Self::Tools,
    Self::Threads,
    Self::Worktrees,
    Self::Archive,
    Self::About,
  ];

  pub(crate) fn glyph(self) -> &'static Icon {
    match self {
      Self::About => &component::glyph::INFO,
      Self::Appearance => &component::glyph::PALETTE,
      Self::Archive => &component::glyph::ARCHIVE,
      Self::General => &component::glyph::SLIDERS,
      Self::Keybindings => &component::glyph::KEYBOARD,
      Self::Providers => &component::glyph::TERMINAL_SQUARE,
      Self::Threads => &component::glyph::COMPOSE,
      Self::Tools => &component::glyph::WRENCH,
      Self::Worktrees => &component::glyph::BRANCH,
    }
  }

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::About => "About",
      Self::Appearance => "Appearance",
      Self::Archive => "Archive",
      Self::General => "General",
      Self::Keybindings => "Keybindings",
      Self::Providers => "Providers",
      Self::Threads => "Threads",
      Self::Tools => "Tools",
      Self::Worktrees => "Worktrees",
    }
  }

  pub(crate) fn setting(self) -> &'static str {
    match self {
      Self::About => "App",
      Self::Appearance => "Color scheme",
      Self::Archive => "Archived threads",
      Self::General => "Editor",
      Self::Keybindings => "Keyboard shortcuts",
      Self::Providers => "Coding agents",
      Self::Threads => "New threads",
      Self::Tools => "MCP servers",
      Self::Worktrees => "Cleanup",
    }
  }
}
