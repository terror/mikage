use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum ScheduleKind {
  Cron,
  #[default]
  Interval,
  Once,
}

impl ScheduleKind {
  pub(crate) const ALL: [Self; 3] = [Self::Interval, Self::Cron, Self::Once];

  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Cron => "Cron",
      Self::Interval => "Every",
      Self::Once => "Once",
    }
  }

  pub(crate) fn placeholder(self) -> &'static str {
    match self {
      Self::Cron => "Cron expression in server time, such as 0 9 * * 1-5",
      Self::Interval => "Minutes between runs, such as 60",
      Self::Once => "Time, such as 2026-01-01T09:00:00Z",
    }
  }

  pub(crate) fn schedule(self, text: &str) -> Result<Schedule, String> {
    match self {
      Self::Cron => Ok(Schedule::Cron {
        expression: text
          .parse()
          .map_err(|error: CronError| error.to_string())?,
      }),
      Self::Interval => text
        .parse::<NonZeroU32>()
        .map(|minutes| Schedule::Interval { minutes })
        .map_err(|_| "Enter a whole number of minutes.".into()),
      Self::Once => Ok(Schedule::Once {
        at: text
          .parse()
          .map_err(|error: TimestampError| error.to_string())?,
      }),
    }
  }
}
