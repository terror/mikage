use super::*;

#[derive(Parser)]
pub(crate) struct Pin {
  thread: ThreadId,
}

impl Pin {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.thread(self.thread)?;

    remote
      .client
      .run(Command::PinThread {
        pinned: true,
        thread: self.thread,
      })
      .await?;

    Ok(())
  }
}
