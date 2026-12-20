use super::*;

#[derive(Parser)]
#[command(group(ArgGroup::new("schedule")))]
pub(crate) struct Edit {
  #[arg(
    long,
    group = "schedule",
    help = "Run once at <AT>, an RFC 3339 timestamp"
  )]
  at: Option<Timestamp>,
  automation: AutomationId,
  #[arg(
    long,
    group = "schedule",
    help = "Run on 5-field cron expression <CRON> in local time"
  )]
  cron: Option<Cron>,
  #[arg(long, group = "schedule", help = "Run every <EVERY> minutes")]
  every: Option<NonZeroU32>,
  #[arg(long, help = "Run with <HARNESS>")]
  harness: Option<HarnessName>,
  #[arg(long, help = "Send <PROMPT> to the agent")]
  prompt: Option<String>,
  #[arg(long, help = "Title the automation <TITLE>")]
  title: Option<String>,
}

impl Edit {
  pub(crate) async fn run(self, remote: Remote) -> Result {
    let spec = remote.automation(self.automation)?.spec.clone();

    let schedule = match (self.at, self.cron, self.every) {
      (Some(at), _, _) => Schedule::Once { at },
      (_, Some(expression), _) => Schedule::Cron { expression },
      (_, _, Some(minutes)) => Schedule::Interval { minutes },
      (None, None, None) => spec.schedule,
    };

    remote
      .client
      .update_automation(
        self.automation,
        AutomationSpec {
          harness: self.harness.unwrap_or(spec.harness),
          prompt: self.prompt.unwrap_or(spec.prompt),
          schedule,
          title: self.title.unwrap_or(spec.title),
          ..spec
        },
      )
      .await?;

    Ok(())
  }
}
