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
    source: v1::Error,
  },
  #[snafu(display("failed to deserialize `{method}` response"))]
  ResponseDeserialize {
    backtrace: Option<Backtrace>,
    method: &'static str,
    source: serde_json::Error,
  },
  #[snafu(display("failed to spawn agent `{program}`"))]
  Spawn {
    backtrace: Option<Backtrace>,
    program: String,
    source: io::Error,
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
