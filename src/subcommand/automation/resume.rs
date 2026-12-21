use super::*;

#[derive(Parser)]
pub(crate) struct Resume {
  automation: AutomationId,
}

impl Resume {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote
      .client
      .run(Command::PauseAutomation {
        automation: self.automation,
        paused: false,
      })
      .await?;

    Ok(())
  }
}
