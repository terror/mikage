use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UsageLimit {
  Resets { at: Timestamp },
  Resuming { at: Timestamp },
  Unknown,
}

impl UsageLimit {
  #[must_use]
  pub fn at(self) -> Option<Timestamp> {
    match self {
      Self::Resets { at } | Self::Resuming { at } => Some(at),
      Self::Unknown => None,
    }
  }
}
