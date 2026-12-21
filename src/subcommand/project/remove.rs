use super::*;

#[derive(Parser)]
pub(crate) struct Remove {
  #[arg(
    long,
    help = "Also delete the project's threads, their worktrees and its \
            automations"
  )]
  force: bool,
  #[arg(help = "Remove <PROJECT>, a project ID or the project's root")]
  project: String,
}

impl Remove {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    let project = remote.project(&self.project)?;

    remote
      .client
      .run(Command::RemoveProject {
        force: self.force,
        project,
      })
      .await?;

    Ok(())
  }
}
