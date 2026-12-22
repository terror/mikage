use super::*;

pub(crate) struct Grant {
  mcp: Mcp,
  session: SessionId,
  tools: Arc<dyn ToolServer>,
}

impl Grant {
  pub(crate) fn issue(
    tools: &Arc<dyn ToolServer>,
    project: ProjectId,
    thread: ThreadId,
    session: SessionId,
    harness: &Harness,
  ) -> Self {
    Self {
      mcp: tools.issue(project, thread, session, harness),
      session,
      tools: tools.clone(),
    }
  }

  pub(crate) fn mcp(&self) -> Mcp {
    self.mcp.clone()
  }
}

impl Drop for Grant {
  fn drop(&mut self) {
    self.tools.revoke(self.session);
  }
}
