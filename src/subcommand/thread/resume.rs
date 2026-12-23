use super::*;

#[derive(Parser)]
pub(crate) struct Resume {
  #[arg(long, help = "Resume when the usage limit resets")]
  at_reset: bool,
  #[arg(
    long,
    conflicts_with = "at_reset",
    help = "Do not resume when the usage limit resets"
  )]
  cancel: bool,
  thread: ThreadId,
}

impl Resume {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.state.thread(self.thread)?;

    let when = match (self.at_reset, self.cancel) {
      (true, _) => ResumeWhen::AtReset,
      (_, true) => ResumeWhen::Never,
      (false, false) => ResumeWhen::Now,
    };

    remote
      .client
      .run(Command::ResumeLimited {
        thread: self.thread,
        when,
      })
      .await?;

    Ok(())
  }
}
