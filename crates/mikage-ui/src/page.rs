#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Page {
  Appearance,
  CopyOther,
  Files,
  Projects,
  Scope,
  Snooze,
  Sources,
  Theme,
}

impl Page {
  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Appearance => "Change appearance",
      Self::CopyOther => "Copy other",
      Self::Files => "Go to file",
      Self::Projects => "Projects",
      Self::Scope => "Scope sidebar",
      Self::Snooze => "Snooze thread",
      Self::Sources => "Sources",
      Self::Theme => "Change theme",
    }
  }
}
