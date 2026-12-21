use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("failed to connect to `{address}`"))]
  Connect {
    address: SocketAddr,
    backtrace: Option<Backtrace>,
    source: tungstenite::Error,
  },
  #[snafu(display("timed out connecting to `{address}`"))]
  ConnectTimeout {
    address: SocketAddr,
    backtrace: Option<Backtrace>,
  },
  #[snafu(display("connection closed"))]
  ConnectionClosed { backtrace: Option<Backtrace> },
  #[snafu(display("expected hello from `{address}`"))]
  Hello {
    address: SocketAddr,
    backtrace: Option<Backtrace>,
  },
  #[snafu(display("server is a different build `{build}`"))]
  Mismatch {
    backtrace: Option<Backtrace>,
    build: String,
    skew: Skew,
  },
  #[snafu(transparent)]
  PromptText {
    backtrace: Option<Backtrace>,
    source: PromptTextError,
  },
  #[snafu(display("server error: {message}"))]
  Remote {
    backtrace: Option<Backtrace>,
    message: String,
  },
  #[snafu(display("token is not a valid header value"))]
  Token {
    backtrace: Option<Backtrace>,
    source: InvalidHeaderValue,
  },
  #[snafu(display("unexpected response `{response:?}`"))]
  UnexpectedResponse {
    backtrace: Option<Backtrace>,
    response: Response,
  },
  #[snafu(display(
    "failed to connect to `{address}`: is `mikage serve` running?"
  ))]
  Unreachable {
    address: SocketAddr,
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
}
