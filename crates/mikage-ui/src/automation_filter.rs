use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum AutomationFilter {
  #[default]
  Active,
  All,
  Paused,
}

impl AutomationFilter {
  pub(crate) const ALL: [Self; 3] = [Self::Active, Self::Paused, Self::All];

  pub(crate) fn empty(self) -> (&'static str, &'static str) {
    match self {
      Self::Active | Self::All => (
        "Nothing on the clock",
        "Describe what should run above and an agent will set it up.",
      ),
      Self::Paused => (
        "No paused automations",
        "An automation you pause waits here until you resume it.",
      ),
    }
  }

  pub(crate) fn keep(self, automation: &Automation) -> bool {
    match self {
      Self::Active => !automation.paused,
      Self::All => true,
      Self::Paused => automation.paused,
    }
  }

  pub(crate) fn key(self) -> &'static str {
    match self {
      Self::Active => "active",
      Self::All => "all",
      Self::Paused => "paused",
    }
  }

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Active => "Active",
      Self::All => "All",
      Self::Paused => "Paused",
    }
  }
}
