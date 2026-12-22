use super::*;

#[derive(Parser)]
pub(crate) struct Fork {
  #[arg(long, help = "Print JSON")]
  json: bool,
  #[arg(long, help = "Fork from <RUN>'s response instead of the latest one")]
  run: Option<RunId>,
  thread: ThreadId,
}

impl Fork {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.state.thread(self.thread)?;

    if let Some(run) = self.run {
      remote
        .state
        .runs()
        .get(&run)
        .filter(|candidate| candidate.thread == self.thread)
        .context(error::RunNotFound {
          id: run,
          thread: self.thread,
        })?;
    }

    let thread = remote.client.fork_thread(self.thread, self.run).await?;

    if self.json {
      json(&serde_json::json!({ "thread": thread }));
    } else {
      println!("{thread}");
    }

    Ok(())
  }
}
