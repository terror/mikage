use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Session {
  pub harness: HarnessName,
  pub state: SessionState,
  pub thread: ThreadId,
}
