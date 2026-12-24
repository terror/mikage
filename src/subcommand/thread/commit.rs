use super::*;

#[derive(Parser)]
pub(crate) struct Commit {
  #[arg(
    long,
    help = "Commit only on <BRANCH>, which may be the default branch"
  )]
  branch: Option<BranchName>,
  #[arg(long, help = "Use <MESSAGE> instead of a generated commit message")]
  message: Option<String>,
  #[arg(long, help = "Push the commit to the thread's remote")]
  push: bool,
  thread: ThreadId,
}

impl Commit {
  pub(crate) async fn run(self, mut remote: Remote) -> Result {
    remote.state.thread(self.thread)?;

    remote
      .client
      .run(Command::Commit {
        branch: self.branch,
        files: None,
        message: self.message,
        publish: if self.push {
          Publish::Push
        } else {
          Publish::Commit
        },
        thread: self.thread,
      })
      .await?;

    if let Some(CommitState::Committed { commit, .. }) =
      &remote.wait_commit(self.thread).await?.commit
    {
      println!("{commit}");
    }

    Ok(())
  }
}
