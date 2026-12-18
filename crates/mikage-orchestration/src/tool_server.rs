use super::*;

pub trait ToolServer: Send + Sync {
  fn issue(
    &self,
    project: ProjectId,
    thread: ThreadId,
    session: SessionId,
    harness: &HarnessName,
  ) -> Mcp;

  fn revoke(&self, session: SessionId);
}
