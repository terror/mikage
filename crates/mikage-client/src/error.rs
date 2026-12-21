use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("invalid server address `{address}`"))]
  Address {
    address: String,
    backtrace: Option<Backtrace>,
    source: AddrParseError,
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
  #[snafu(display("failed to determine data directory"))]
  DataDir { backtrace: Option<Backtrace> },
  #[snafu(display("data directory is not valid UTF-8"))]
  DataDirUtf8 {
    backtrace: Option<Backtrace>,
    source: camino::FromPathBufError,
  },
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
  #[snafu(display(
    "failed to read server token `{path}`: is `mikage serve` running?"
  ))]
  TokenMissing {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to read server token `{path}`"))]
  TokenRead {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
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
  #[snafu(display("`{name}` is not valid UTF-8"))]
  Variable {
    backtrace: Option<Backtrace>,
    name: &'static str,
    source: env::VarError,
  },
}
