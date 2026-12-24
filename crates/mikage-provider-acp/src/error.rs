use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("connection closed before `{method}` response"))]
  ConnectionClosed {
    backtrace: Option<Backtrace>,
    method: &'static str,
  },
  #[snafu(display("failed to kill agent"))]
  Kill {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to create log file `{path}`"))]
  LogCreate {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("agent returned error for `{method}`"))]
  Remote {
    backtrace: Option<Backtrace>,
    method: &'static str,
    #[snafu(source(from(v1::Error, RemoteError::from)))]
    source: RemoteError,
  },
  #[snafu(display("failed to deserialize `{method}` response"))]
  ResponseDeserialize {
    backtrace: Option<Backtrace>,
    method: &'static str,
    source: serde_json::Error,
  },
  #[snafu(display("session failed"))]
  Session {
    backtrace: Option<Backtrace>,
    source: mikage_provider::Error,
  },
  #[snafu(display("session ended before the turn did"))]
  SessionEnded { backtrace: Option<Backtrace> },
  #[snafu(display("failed to spawn agent `{program}`"))]
  Spawn {
    backtrace: Option<Backtrace>,
    program: String,
    source: io::Error,
  },
  #[snafu(display("failed to create temporary directory"))]
  TempDir {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("`{program}` failed with {status}: {stderr}"))]
  TextExit {
    backtrace: Option<Backtrace>,
    program: String,
    status: ExitStatus,
    stderr: String,
  },
  #[snafu(display("failed to read `{path}`"))]
  TextOutput {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("`{program}` printed invalid UTF-8"))]
  TextUtf8 {
    backtrace: Option<Backtrace>,
    program: String,
    source: FromUtf8Error,
  },
  #[snafu(display("failed to wait for `{program}`"))]
  TextWait {
    backtrace: Option<Backtrace>,
    program: String,
    source: io::Error,
  },
  #[snafu(display("turn failed: {message}"))]
  TurnFailed {
    backtrace: Option<Backtrace>,
    message: String,
  },
  #[snafu(display("unsupported protocol version `{actual}`"))]
  UnsupportedProtocolVersion {
    actual: ProtocolVersion,
    backtrace: Option<Backtrace>,
  },
  #[snafu(display("failed to write to agent"))]
  Write {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
}

impl Error {
  pub(crate) fn limited(&self) -> Option<TurnOutcome> {
    let Self::Remote { source, .. } = self else {
      return None;
    };

    source.limited()
  }

  pub fn missing(&self) -> bool {
    matches!(
      self,
      Self::Spawn { source, .. } if source.kind() == io::ErrorKind::NotFound,
    )
  }

  pub fn unauthenticated(&self) -> bool {
    matches!(
      self,
      Self::Remote { source, .. } if source.code == v1::ErrorCode::AuthRequired,
    )
  }
}
