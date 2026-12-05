use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("tailscale has no IPv4 address"))]
  Address { backtrace: Option<Backtrace> },
  #[snafu(display(
    "`{command}` failed: {}",
    stderr.trim_ascii().escape_ascii()
  ))]
  Command {
    backtrace: Option<Backtrace>,
    command: String,
    stderr: Vec<u8>,
  },
  #[snafu(display("failed to parse output of `{command}`"))]
  Deserialize {
    backtrace: Option<Backtrace>,
    command: String,
    source: serde_json::Error,
  },
  #[snafu(display("failed to run `{command}`"))]
  Spawn {
    backtrace: Option<Backtrace>,
    command: String,
    source: io::Error,
  },
  #[snafu(display("`{command}` timed out"))]
  Timeout {
    backtrace: Option<Backtrace>,
    command: String,
  },
}
