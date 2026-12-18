use super::*;

#[derive(Parser)]
pub(crate) struct Cancel {
  thread: ThreadId,
}

impl Cancel {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.thread(self.thread)?;

    let run = remote
      .running(self.thread)
      .context(error::ThreadIdle { id: self.thread })?;

    remote.client.cancel(run).await?;

    Ok(())
  }
}
