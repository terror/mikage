#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Rival {
  Hidden,
  Listed,
  Replaced,
}

impl Rival {
  pub(crate) fn hides(self, available: bool) -> bool {
    match self {
      Self::Hidden => true,
      Self::Listed => false,
      Self::Replaced => available,
    }
  }
}
