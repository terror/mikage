use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Pane {
  Appearance,
  General,
  Providers,
  Threads,
}

impl Pane {
  pub(crate) const ALL: [Self; 4] = [
    Self::General,
    Self::Appearance,
    Self::Providers,
    Self::Threads,
  ];

  pub(crate) fn glyph(self) -> &'static Icon {
    match self {
      Self::Appearance => &component::glyph::PALETTE,
      Self::General => &component::glyph::SLIDERS,
      Self::Providers => &component::glyph::TERMINAL_SQUARE,
      Self::Threads => &component::glyph::COMPOSE,
    }
  }

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Appearance => "Appearance",
      Self::General => "General",
      Self::Providers => "Providers",
      Self::Threads => "Threads",
    }
  }

  pub(crate) fn setting(self) -> &'static str {
    match self {
      Self::Appearance => "Color scheme",
      Self::General => "Editor",
      Self::Providers => "Coding agents",
      Self::Threads => "New threads",
    }
  }
}
