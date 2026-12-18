use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Run {
  pub origin: Origin,
  pub prompt: String,
  pub session: Option<SessionId>,
  pub state: RunState,
  pub thread: ThreadId,
  pub transcript: Transcript,
}
