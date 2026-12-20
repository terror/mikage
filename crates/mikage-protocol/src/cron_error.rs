use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum CronError {
  #[snafu(display("cron expression `{expression}` must have 5 fields"))]
  Fields { expression: String },
  #[snafu(display("invalid cron expression `{expression}`: {source}"))]
  Invalid {
    expression: String,
    source: croner::errors::CronError,
  },
}
