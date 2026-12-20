use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("server build changed to `{}`", build.as_deref().unwrap_or("unknown")))]
  BuildChanged {
    backtrace: Option<Backtrace>,
    build: Option<String>,
  },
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
}
