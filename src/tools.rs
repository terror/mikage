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
    harness: &Harness,
  ) -> Mcp {
    Mcp {
      bridge: self.bridge.clone(),
      instructions: mikage_tools::instructions(harness.exposure),
      token: self.credentials.issue(Caller {
        exposure: harness.exposure,
        harness: harness.name.clone(),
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
