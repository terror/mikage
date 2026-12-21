use super::*;

#[derive(Parser)]
pub(crate) struct Delete {
  thread: ThreadId,
}

impl Delete {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.thread(self.thread)?;

    remote
      .client
      .run(Command::DeleteThread {
        thread: self.thread,
      })
      .await?;

    Ok(())
  }
}
