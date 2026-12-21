use super::*;

#[derive(Parser)]
pub(crate) struct Archive {
  thread: ThreadId,
}

impl Archive {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.thread(self.thread)?;

    remote
      .client
      .run(Command::ArchiveThread {
        archived: true,
        thread: self.thread,
      })
      .await?;

    Ok(())
  }
}
