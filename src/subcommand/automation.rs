use super::*;

mod add;
mod edit;
mod list;
mod pause;
mod remove;
mod resume;
mod run;

#[derive(Parser)]
pub(crate) struct Automations {
  #[command(subcommand)]
  action: Action,
  #[arg(
    long,
    default_value = ADDRESS,
    global = true,
    help = "Connect to server at <SERVER>"
  )]
  server: SocketAddr,
}

#[derive(Parser)]
enum Action {
  #[command(about = "Send <PROMPT> on a schedule")]
  Add(add::Add),
  #[command(about = "Change <AUTOMATION>'s title, prompt, schedule or harness")]
  Edit(edit::Edit),
  #[command(about = "List automations")]
  List(list::List),
  #[command(about = "Pause <AUTOMATION>")]
  Pause(pause::Pause),
  #[command(about = "Delete <AUTOMATION>")]
  Remove(remove::Remove),
  #[command(about = "Resume <AUTOMATION>")]
  Resume(resume::Resume),
  #[command(about = "Run <AUTOMATION> now")]
  Run(run::Run),
}

impl Automations {
  pub(crate) async fn run(self, data: &Utf8Path) -> Result {
    let remote = Remote::connect(self.server, data).await?;

    match self.action {
      Action::Add(add) => add.run(remote).await,
      Action::Edit(edit) => edit.run(remote).await,
      Action::List(list) => {
        list.run(&remote);
        Ok(())
      }
      Action::Pause(pause) => pause.run(remote).await,
      Action::Remove(removal) => removal.run(remote).await,
      Action::Resume(resume) => resume.run(remote).await,
      Action::Run(run) => run.run(remote).await,
    }
  }
}
