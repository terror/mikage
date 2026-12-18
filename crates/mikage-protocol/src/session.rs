use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Session {
  pub harness: HarnessName,
  pub state: SessionState,
  pub thread: ThreadId,
}
