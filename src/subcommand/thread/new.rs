use super::*;

#[derive(Parser)]
pub(crate) struct New {
  #[arg(long, help = "Cut the worktree from <BASE>")]
  base: Option<String>,
  #[arg(
    long,
    conflicts_with = "base",
    help = "Work in the current checkout instead of a new worktree"
  )]
  checkout: bool,
  #[arg(long, help = "Print JSON")]
  json: bool,
  #[arg(long, help = "Create thread in <REPOSITORY>")]
  repository: Option<Utf8PathBuf>,
  #[arg(help = "Title the thread <TITLE>")]
  title: String,
}

impl New {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    let repository = repository(self.repository)?;

    let project = remote.client.open_project(&repository).await?;

    let placement = if self.checkout {
      Placement::Checkout
    } else {
      Placement::Worktree { base: self.base }
    };

    let thread = remote
      .client
      .create_thread(project, &self.title, placement)
      .await?;

    if self.json {
      json(&serde_json::json!({ "thread": thread }));
    } else {
      println!("{thread}");
    }

    Ok(())
  }
}
