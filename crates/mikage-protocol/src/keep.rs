use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Keep {
  Any,
  Tracked,
  Uncommitted,
}

impl Keep {
  pub const ALL: [Self; 3] = [Self::Uncommitted, Self::Tracked, Self::Any];

  #[must_use]
  pub fn find(key: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|keep| keep.to_string() == key)
  }
}

impl Display for Keep {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Any => write!(f, "any"),
      Self::Tracked => write!(f, "tracked"),
      Self::Uncommitted => write!(f, "uncommitted"),
    }
  }
}
