use super::*;

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Kind {
  Added,
  Fixed,
  Misc,
}

impl Display for Kind {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Added => write!(f, "Added"),
      Self::Fixed => write!(f, "Fixed"),
      Self::Misc => write!(f, "Misc"),
    }
  }
}

impl From<&str> for Kind {
  fn from(title: &str) -> Self {
    match title.split_whitespace().next() {
      Some("Add" | "Support") => Self::Added,
      Some("Fix") => Self::Fixed,
      _ => Self::Misc,
    }
  }
}
