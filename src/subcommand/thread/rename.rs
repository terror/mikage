use super::*;

#[derive(Parser)]
pub(crate) struct Rename {
  thread: ThreadId,
  title: String,
}

impl Rename {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.thread(self.thread)?;

    remote
      .client
      .run(Command::RenameThread {
        thread: self.thread,
        title: self.title,
      })
      .await?;

    Ok(())
  }
}
