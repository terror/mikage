use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("connection closed"))]
  Closed { backtrace: Option<Backtrace> },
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
  #[snafu(display("failed to decode frame"))]
  Decode {
    backtrace: Option<Backtrace>,
    source: postcard::Error,
  },
  #[snafu(display("tmux control mode client disconnected"))]
  Disconnected { backtrace: Option<Backtrace> },
  #[snafu(display("failed to encode frame"))]
  Encode {
    backtrace: Option<Backtrace>,
    source: postcard::Error,
  },
  #[snafu(display(
    "frame of {length} bytes exceeds the limit of {FRAME_LIMIT} bytes"
  ))]
  FrameLength {
    backtrace: Option<Backtrace>,
    length: usize,
  },
  #[snafu(display("peer does not speak the mikage protocol"))]
  Handshake { backtrace: Option<Backtrace> },
  #[snafu(display(
    "output for pane {pane} starts at offset {received} but offset \
     {expected} was expected"
  ))]
  Offset {
    backtrace: Option<Backtrace>,
    expected: u64,
    pane: PaneId,
    received: u64,
  },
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
  #[snafu(display("failed to read from connection"))]
  Receive {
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
  #[snafu(display("failed to write to connection"))]
  Send {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to spawn tmux"))]
  Spawn {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("connection closed in the middle of a frame"))]
  Truncated { backtrace: Option<Backtrace> },
  #[snafu(display(
    "protocol version mismatch: ours is {ours} but theirs is {theirs}"
  ))]
  Version {
    backtrace: Option<Backtrace>,
    ours: u32,
    theirs: u32,
  },
  #[snafu(display("failed to write to tmux"))]
  Write {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
}
