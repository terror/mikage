use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Caller {
  pub exposure: Exposure,
  pub harness: HarnessName,
  pub project: ProjectId,
  pub session: SessionId,
  pub thread: ThreadId,
}
