use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum CloneState {
  Cloning {
    percent: Option<u8>,
    stage: CloneStage,
  },
  Failed {
    message: String,
  },
}

impl CloneState {
  #[must_use]
  pub fn pending(&self) -> bool {
    match self {
      Self::Cloning { .. } => true,
      Self::Failed { .. } => false,
    }
  }
}
