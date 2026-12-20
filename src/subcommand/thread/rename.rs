use super::*;

#[derive(Parser)]
pub(crate) struct Rename {
  thread: ThreadId,
  title: String,
}

impl Rename {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.thread(self.thread)?;

    remote.client.rename_thread(self.thread, self.title).await?;

    Ok(())
  }
}
