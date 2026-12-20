use super::*;

#[derive(Parser)]
pub(crate) struct Run {
  automation: AutomationId,
  #[arg(long, help = "Print JSON")]
  json: bool,
}

impl Run {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    let (thread, run) = remote.client.run_automation(self.automation).await?;

    if self.json {
      json(&serde_json::json!({ "run": run, "thread": thread }));
    } else {
      println!("{thread}");
    }

    Ok(())
  }
}
