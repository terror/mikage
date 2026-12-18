use super::*;

pub(crate) struct Tools {
  pub(crate) bridge: Utf8PathBuf,
  pub(crate) credentials: Arc<Credentials>,
  pub(crate) url: String,
}

impl ToolServer for Tools {
  fn issue(
    &self,
    project: ProjectId,
    thread: ThreadId,
    session: SessionId,
    harness: &HarnessName,
  ) -> Mcp {
    Mcp {
      bridge: self.bridge.clone(),
      token: self.credentials.issue(Caller {
        harness: harness.clone(),
        project,
        session,
        thread,
      }),
      url: self.url.clone(),
    }
  }

  fn revoke(&self, session: SessionId) {
    self.credentials.revoke(session);
  }
}
