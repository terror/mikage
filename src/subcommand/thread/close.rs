use super::*;

#[derive(Parser)]
pub(crate) struct Close {
  thread: ThreadId,
}

impl Close {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.thread(self.thread)?;

    remote
      .client
      .run(Command::CloseThread {
        thread: self.thread,
      })
      .await?;

    Ok(())
  }
}
