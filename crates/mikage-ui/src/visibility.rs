#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Visibility {
  Hidden,
  Shown,
}

impl Visibility {
  pub(crate) fn toggle(self) -> Self {
    match self {
      Self::Hidden => Self::Shown,
      Self::Shown => Self::Hidden,
    }
  }
}
