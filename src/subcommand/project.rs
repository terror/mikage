use super::*;

mod list;
mod remove;

#[derive(Parser)]
pub(crate) struct Projects {
  #[command(subcommand)]
  action: Action,
  #[command(flatten)]
  server: ServerArguments,
}

#[derive(Parser)]
enum Action {
  #[command(about = "List projects")]
  List(list::List),
  #[command(
    about = "Remove <PROJECT>; with --force, also delete its threads, their \
             worktrees and its automations"
  )]
  Remove(remove::Remove),
}

impl Projects {
  pub(crate) async fn run(self, data: &Utf8Path) -> Result {
    let remote = self.server.connect(data).await?;

    match self.action {
      Action::List(list) => list.run(remote).await,
      Action::Remove(removal) => removal.run(remote).await,
    }
  }
}
