#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Page {
  Appearance,
  CopyOther,
  Projects,
  Scope,
  Snooze,
}

impl Page {
  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Appearance => "Change appearance",
      Self::CopyOther => "Copy other",
      Self::Projects => "Projects",
      Self::Scope => "Scope sidebar",
      Self::Snooze => "Snooze thread",
    }
  }
}
