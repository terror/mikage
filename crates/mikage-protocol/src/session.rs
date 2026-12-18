use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Session {
  pub harness: HarnessName,
  pub native: Option<String>,
  pub state: SessionState,
  pub thread: ThreadId,
}
