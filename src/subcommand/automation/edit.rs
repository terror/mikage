use super::*;

#[derive(Parser)]
pub(crate) struct Edit {
  automation: AutomationId,
  #[command(flatten)]
  cadence: ScheduleArguments,
  #[arg(long, help = "Run with <HARNESS>")]
  harness: Option<HarnessName>,
  #[arg(long, help = "Send <PROMPT> to the agent")]
  prompt: Option<String>,
  #[arg(long, help = "Title the automation <TITLE>")]
  title: Option<String>,
}

impl Edit {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    let spec = remote.state.automation(self.automation)?.spec.clone();

    let schedule = self.cadence.schedule().unwrap_or(spec.schedule);

    remote
      .client
      .run(Command::UpdateAutomation {
        automation: self.automation,
        spec: AutomationSpec {
          harness: self.harness.unwrap_or(spec.harness),
          prompt: self.prompt.unwrap_or(spec.prompt),
          schedule,
          title: self.title.unwrap_or(spec.title),
          ..spec
        },
      })
      .await?;

    Ok(())
  }
}
