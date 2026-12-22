use {self::schedule_arguments::ScheduleArguments, super::*};

mod add;
mod edit;
mod list;
mod run;
mod schedule_arguments;

#[derive(Parser)]
pub(crate) struct Automations {
  #[command(subcommand)]
  action: Action,
  #[command(flatten)]
  server: ServerArguments,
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
  Pause { automation: AutomationId },
  #[command(about = "Delete <AUTOMATION>")]
  Remove { automation: AutomationId },
  #[command(about = "Resume <AUTOMATION>")]
  Resume { automation: AutomationId },
  #[command(about = "Run <AUTOMATION> now")]
  Run(run::Run),
}

impl Automations {
  pub(crate) async fn run(self, data: &Utf8Path) -> Result {
    let remote = self.server.connect(data).await?;

    let command = match self.action {
      Action::Add(add) => return add.run(remote).await,
      Action::Edit(edit) => return edit.run(remote).await,
      Action::List(list) => return list.run(remote).await,
      Action::Pause { automation } => Command::PauseAutomation {
        automation,
        paused: true,
      },
      Action::Remove { automation } => Command::DeleteAutomation { automation },
      Action::Resume { automation } => Command::PauseAutomation {
        automation,
        paused: false,
      },
      Action::Run(run) => return run.run(remote).await,
    };

    remote.client.run(command).await?;

    Ok(())
  }
}
