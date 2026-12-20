use super::*;

#[derive(Parser)]
pub(crate) struct Resume {
  automation: AutomationId,
}

impl Resume {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    remote.client.resume_automation(self.automation).await?;

    Ok(())
  }
}
