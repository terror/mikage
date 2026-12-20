#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Page {
  Appearance,
  CopyOther,
  Projects,
}

impl Page {
  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Appearance => "Change appearance",
      Self::CopyOther => "Copy other",
      Self::Projects => "Projects",
    }
  }
}
