use super::*;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, rename_all = "snake_case", tag = "type")]
pub(crate) enum ScheduleArgument {
  Cron {
    #[schemars(
      description = "5-field cron expression in the server's local time, \
                     such as 0 9 * * 1-5."
    )]
    expression: String,
  },
  Interval {
    #[schemars(range(min = 1))]
    minutes: u32,
  },
  Once {
    #[schemars(description = "RFC 3339 time with an offset, such as \
                     2026-01-01T09:00:00+01:00.")]
    at: String,
  },
}

impl ScheduleArgument {
  pub(crate) fn schedule(self) -> Result<Schedule, ToolError> {
    match self {
      Self::Cron { expression } => Ok(Schedule::Cron {
        expression: expression.parse()?,
      }),
      Self::Interval { minutes } => Ok(Schedule::Interval {
        minutes: NonZeroU32::new(minutes).context(tool_error::IntervalZero)?,
      }),
      Self::Once { at } => Ok(Schedule::Once { at: at.parse()? }),
    }
  }
}
