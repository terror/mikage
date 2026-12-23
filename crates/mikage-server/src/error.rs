use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("failed to bind `{address}`"))]
  Bind {
    address: SocketAddr,
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to deserialize client message"))]
  ClientMessageDeserialize {
    backtrace: Option<Backtrace>,
    source: serde_json::Error,
  },
  #[snafu(display(
    "the database can no longer be written: free some disk space or check the \
    disk, then start mikage again"
  ))]
  DatabaseFailed { backtrace: Option<Backtrace> },
  #[snafu(display("websocket handshake failed"))]
  Handshake {
    backtrace: Option<Backtrace>,
    source: tungstenite::Error,
  },
  #[snafu(display("websocket handshake timed out"))]
  HandshakeTimeout { backtrace: Option<Backtrace> },
  #[snafu(display(
    "a part of the server stopped unexpectedly: start mikage again; its log \
    has the details"
  ))]
  Internal { backtrace: Option<Backtrace> },
  #[snafu(display("client fell behind"))]
  Lagged { backtrace: Option<Backtrace> },
  #[snafu(display("failed to get local address"))]
  LocalAddress {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(transparent)]
  Orchestration {
    backtrace: Option<Backtrace>,
    source: mikage_orchestration::Error,
  },
  #[snafu(display("failed to read token `{path}`"))]
  TokenRead {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to write token `{path}`"))]
  TokenWrite {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to receive websocket message"))]
  WebSocketReceive {
    backtrace: Option<Backtrace>,
    source: tungstenite::Error,
  },
  #[snafu(display("failed to send websocket message"))]
  WebSocketSend {
    backtrace: Option<Backtrace>,
    source: tungstenite::Error,
  },
}
