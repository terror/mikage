use super::*;

#[derive(Parser)]
pub(crate) struct Reopen {
  thread: ThreadId,
}

impl Reopen {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.thread(self.thread)?;

    remote
      .client
      .run(Command::ReopenThread {
        thread: self.thread,
      })
      .await?;

    Ok(())
  }
}
