use super::*;

#[derive(Parser)]
pub(crate) struct Wake {
  thread: ThreadId,
}

impl Wake {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.thread(self.thread)?;

    remote
      .client
      .run(Command::WakeThread {
        thread: self.thread,
      })
      .await?;

    Ok(())
  }
}
