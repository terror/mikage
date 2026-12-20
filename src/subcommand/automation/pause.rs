use super::*;

#[derive(Parser)]
pub(crate) struct Pause {
  automation: AutomationId,
}

impl Pause {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.client.pause_automation(self.automation).await?;

    Ok(())
  }
}
