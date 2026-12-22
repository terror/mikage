use super::*;

#[derive(Parser)]
pub(crate) struct Rewind {
  #[arg(long, help = "Also restore the worktree to <RUN>'s checkpoint")]
  files: bool,
  #[arg(index = 2)]
  run: RunId,
  #[arg(index = 1)]
  thread: ThreadId,
}

impl Rewind {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.state.thread(self.thread)?;

    let prompt = remote
      .state
      .runs()
      .get(&self.run)
      .filter(|run| run.thread == self.thread)
      .context(error::RunNotFound {
        id: self.run,
        thread: self.thread,
      })?
      .prompt
      .clone();

    remote
      .client
      .run(Command::Rewind {
        files: self.files,
        run: self.run,
      })
      .await?;

    println!("{prompt}");

    Ok(())
  }
}
