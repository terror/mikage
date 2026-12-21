use super::*;

#[derive(Parser)]
pub(crate) struct Pause {
  automation: AutomationId,
}

impl Pause {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote
      .client
      .run(Command::PauseAutomation {
        automation: self.automation,
        paused: true,
      })
      .await?;

    Ok(())
  }
}
