use super::*;

#[derive(Parser)]
pub(crate) struct Cancel {
  #[arg(long, help = "Cancel <RUN> instead of the oldest active run")]
  run: Option<RunId>,
  thread: ThreadId,
}

impl Cancel {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.state.thread(self.thread)?;

    let run = match self.run {
      Some(run) => run,
      None => remote
        .running(self.thread)
        .context(error::ThreadIdle { id: self.thread })?,
    };

    remote.client.run(Command::Cancel { run }).await?;

    Ok(())
  }
}
