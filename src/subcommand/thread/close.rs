use super::*;

#[derive(Parser)]
pub(crate) struct Close {
  thread: ThreadId,
}

impl Close {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.thread(self.thread)?;

    for session in remote.sessions(self.thread) {
      remote.client.end_session(session).await?;
    }

    remote.client.close_thread(self.thread).await?;

    Ok(())
  }
}
