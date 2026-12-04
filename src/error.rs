use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("tmux command failed: {message}"))]
  Command {
    backtrace: Option<Backtrace>,
    message: String,
  },
  #[snafu(display("invalid command `{}`", command.escape_default()))]
  CommandInvalid {
    backtrace: Option<Backtrace>,
    command: String,
  },
  #[snafu(display("tmux control mode client disconnected"))]
  Disconnected { backtrace: Option<Backtrace> },
  #[snafu(display("malformed control mode line `{}`", line.escape_ascii()))]
  Parse {
    backtrace: Option<Backtrace>,
    line: Vec<u8>,
  },
  #[snafu(display("failed to read from tmux"))]
  Read {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display(
    "expected {expected} replies to `{}` but received {received}",
    command.escape_default()
  ))]
  Replies {
    backtrace: Option<Backtrace>,
    command: String,
    expected: usize,
    received: usize,
  },
  #[snafu(display("failed to spawn tmux"))]
  Spawn {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to write to tmux"))]
  Write {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
}
