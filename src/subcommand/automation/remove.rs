use super::*;

#[derive(Parser)]
pub(crate) struct Remove {
  automation: AutomationId,
}

impl Remove {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.client.delete_automation(self.automation).await?;

    Ok(())
  }
}
