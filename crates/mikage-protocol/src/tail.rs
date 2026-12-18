use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Tail {
  pub run: RunId,
  pub session: SessionId,
  pub transcript: Transcript,
}
