use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Pane {
  Appearance,
  Automations,
  General,
  Providers,
}

impl Pane {
  pub(crate) const ALL: [Self; 4] = [
    Self::General,
    Self::Appearance,
    Self::Providers,
    Self::Automations,
  ];

  pub(crate) fn glyph(self) -> &'static Icon {
    match self {
      Self::Appearance => &component::glyph::PALETTE,
      Self::Automations => &component::glyph::CLOCK,
      Self::General => &component::glyph::SLIDERS,
      Self::Providers => &component::glyph::TERMINAL_SQUARE,
    }
  }

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Appearance => "Appearance",
      Self::Automations => "Automations",
      Self::General => "General",
      Self::Providers => "Providers",
    }
  }

  pub(crate) fn setting(self) -> &'static str {
    match self {
      Self::Appearance => "Color scheme",
      Self::Automations => "Scheduled prompts",
      Self::General => "Editor",
      Self::Providers => "Coding agents",
    }
  }
}
