use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Run {
  pub prompt: String,
  pub session: SessionId,
  pub state: RunState,
  pub transcript: Transcript,
}
