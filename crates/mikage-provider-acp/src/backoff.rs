use super::*;

#[derive(Debug, Default)]
pub(crate) enum Backoff {
  #[default]
  Idle,
  Replied(Retry),
  Waiting(Retry),
}

impl Backoff {
  pub(crate) fn retry(&self) -> Option<&Retry> {
    match self {
      Self::Idle => None,
      Self::Replied(retry) | Self::Waiting(retry) => Some(retry),
    }
  }
}
