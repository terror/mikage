use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("connection closed"))]
  Closed { backtrace: Option<Backtrace> },
  #[snafu(display("failed to decode frame"))]
  Decode {
    backtrace: Option<Backtrace>,
    source: postcard::Error,
  },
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
  #[snafu(display("failed to read from connection"))]
  Receive {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to write to connection"))]
  Send {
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
}
