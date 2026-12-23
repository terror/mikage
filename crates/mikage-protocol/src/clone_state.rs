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
