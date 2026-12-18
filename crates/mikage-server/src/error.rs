use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("failed to accept connection"))]
  Accept {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("approval `{id}` has no live permission request"))]
  ApprovalNotLive {
    backtrace: Option<Backtrace>,
    id: ApprovalId,
  },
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
  #[snafu(display("failed to create data directory `{path}`"))]
  DataDirectory {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to invoke `git {command}`"))]
  GitInvoke {
    backtrace: Option<Backtrace>,
    command: String,
    source: io::Error,
  },
  #[snafu(display("`git {command}` failed: {stderr}"))]
  GitStatus {
    backtrace: Option<Backtrace>,
    command: String,
    stderr: String,
  },
  #[snafu(display("`git {command}` output is not valid UTF-8"))]
  GitUtf8 {
    backtrace: Option<Backtrace>,
    command: String,
    source: FromUtf8Error,
  },
  #[snafu(display("websocket handshake failed"))]
  Handshake {
    backtrace: Option<Backtrace>,
    source: tungstenite::Error,
  },
  #[snafu(display("harness `{name}` not found"))]
  HarnessNotFound {
    backtrace: Option<Backtrace>,
    name: HarnessName,
  },
  #[snafu(display("failed to get local address"))]
  LocalAddress {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to create log file `{path}`"))]
  LogCreate {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("project `{id}` not found"))]
  ProjectNotFound {
    backtrace: Option<Backtrace>,
    id: ProjectId,
  },
  #[snafu(transparent)]
  Provider {
    backtrace: Option<Backtrace>,
    source: mikage_provider_acp::Error,
  },
  #[snafu(display("run `{id}` not found"))]
  RunNotFound {
    backtrace: Option<Backtrace>,
    id: RunId,
  },
  #[snafu(display("run `{id}` is not running"))]
  RunNotRunning {
    backtrace: Option<Backtrace>,
    id: RunId,
  },
  #[snafu(display("session `{id}` is not live"))]
  SessionNotLive {
    backtrace: Option<Backtrace>,
    id: SessionId,
  },
  #[snafu(transparent)]
  State {
    backtrace: Option<Backtrace>,
    source: StateError,
  },
  #[snafu(transparent)]
  Storage {
    backtrace: Option<Backtrace>,
    source: mikage_storage::Error,
  },
  #[snafu(display("thread `{id}` not found"))]
  ThreadNotFound {
    backtrace: Option<Backtrace>,
    id: ThreadId,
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
