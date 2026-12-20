#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Split {
  SideBySide,
  Stacked,
}

impl Split {
  pub(crate) fn label(self) -> &'static str {
    match self {
      Self::SideBySide => "Side by side",
      Self::Stacked => "Stacked",
    }
  }
}
