use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Pane {
  Appearance,
  Automations,
  General,
}

impl Pane {
  pub(crate) const ALL: [Self; 3] =
    [Self::General, Self::Appearance, Self::Automations];

  pub(crate) fn glyph(self) -> &'static Icon {
    match self {
      Self::Appearance => &component::glyph::PALETTE,
      Self::Automations => &component::glyph::CLOCK,
      Self::General => &component::glyph::SLIDERS,
    }
  }

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Appearance => "Appearance",
      Self::Automations => "Automations",
      Self::General => "General",
    }
  }

  pub(crate) fn setting(self) -> &'static str {
    match self {
      Self::Appearance => "Color scheme",
      Self::Automations => "Scheduled prompts",
      Self::General => "Editor",
    }
  }
}
