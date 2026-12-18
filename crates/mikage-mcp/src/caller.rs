use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Caller {
  pub harness: HarnessName,
  pub project: ProjectId,
  pub session: SessionId,
  pub thread: ThreadId,
}
