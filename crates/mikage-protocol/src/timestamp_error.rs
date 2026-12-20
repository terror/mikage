use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum TimestampError {
  #[snafu(display("invalid timestamp `{timestamp}`: {source}"))]
  Invalid {
    source: chrono::ParseError,
    timestamp: String,
  },
}
