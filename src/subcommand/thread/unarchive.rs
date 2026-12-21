use super::*;

#[derive(Parser)]
pub(crate) struct Unarchive {
  thread: ThreadId,
}

impl Unarchive {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.thread(self.thread)?;

    remote
      .client
      .run(Command::ArchiveThread {
        archived: false,
        thread: self.thread,
      })
      .await?;

    Ok(())
  }
}
