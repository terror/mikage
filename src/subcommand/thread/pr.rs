use super::*;

#[derive(Parser)]
pub(crate) struct Pr {
  #[arg(
    long,
    help = "Commit uncommitted changes with <MESSAGE> instead of a generated \
            message"
  )]
  message: Option<String>,
  thread: ThreadId,
}

impl Pr {
  pub(crate) async fn run(self, mut remote: Remote) -> Result {
    remote.state.thread(self.thread)?;

    remote
      .client
      .run(Command::Commit {
        branch: None,
        files: None,
        message: self.message,
        publish: Publish::PullRequest,
        thread: self.thread,
      })
      .await?;

    if let Some(pull_request) =
      &remote.wait_commit(self.thread).await?.pull_request
    {
      println!("{}", pull_request.url);
    }

    Ok(())
  }
}
