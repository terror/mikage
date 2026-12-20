use super::*;

#[derive(Parser)]
pub(crate) struct New {
  #[arg(long, help = "Cut the worktree from <BASE>")]
  base: Option<String>,
  #[arg(long, help = "Print JSON")]
  json: bool,
  #[arg(long, help = "Create thread in <REPOSITORY>")]
  repository: Option<Utf8PathBuf>,
  #[arg(help = "Title the thread <TITLE>")]
  title: String,
}

impl New {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    let repository = self.repository.map_or_else(current_dir, Ok)?;

    let project = remote.client.open_project(&repository).await?;

    let thread = remote
      .client
      .create_thread(project, &self.title, self.base.as_deref())
      .await?;

    if self.json {
      json(&serde_json::json!({ "thread": thread }));
    } else {
      println!("{thread}");
    }

    Ok(())
  }
}
