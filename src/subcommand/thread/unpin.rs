use super::*;

#[derive(Parser)]
pub(crate) struct Unpin {
  thread: ThreadId,
}

impl Unpin {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.thread(self.thread)?;

    remote
      .client
      .run(Command::PinThread {
        pinned: false,
        thread: self.thread,
      })
      .await?;

    Ok(())
  }
}
