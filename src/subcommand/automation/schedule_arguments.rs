use super::*;

#[derive(Args)]
#[group(id = "schedule", multiple = false)]
pub(crate) struct ScheduleArguments {
  #[arg(long, help = "Run once at <AT>, an RFC 3339 timestamp")]
  at: Option<Timestamp>,
  #[arg(long, help = "Run on 5-field cron expression <CRON> in local time")]
  cron: Option<Cron>,
  #[arg(long, help = "Run every <EVERY> minutes")]
  every: Option<NonZeroU32>,
}

impl ScheduleArguments {
  pub(crate) fn schedule(self) -> Option<Schedule> {
    match (self.at, self.cron, self.every) {
      (Some(at), _, _) => Some(Schedule::Once { at }),
      (_, Some(expression), _) => Some(Schedule::Cron { expression }),
      (_, _, Some(minutes)) => Some(Schedule::Interval { minutes }),
      (None, None, None) => None,
    }
  }
}
