use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("pi rejected `{command}`: {message}"))]
  Command {
    backtrace: Option<Backtrace>,
    command: &'static str,
    message: String,
  },
  #[snafu(display("connection closed before `{command}` response"))]
  ConnectionClosed {
    backtrace: Option<Backtrace>,
    command: &'static str,
  },
  #[snafu(display("failed to deserialize `{command}` response"))]
  Deserialize {
    backtrace: Option<Backtrace>,
    command: &'static str,
    source: serde_json::Error,
  },
  #[snafu(display("failed to write extension `{path}`"))]
  ExtensionWrite {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to create log file `{path}`"))]
  LogCreate {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("model failed: {message}"))]
  ModelFailed {
    backtrace: Option<Backtrace>,
    message: String,
  },
  #[snafu(display("pi models are named `provider/model`, not `{model}`"))]
  ModelFormat {
    backtrace: Option<Backtrace>,
    model: String,
  },
  #[snafu(display("no model is configured"))]
  NoModel { backtrace: Option<Backtrace> },
  #[snafu(display("failed to create process group"))]
  ProcessGroup {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("failed to serialize `{command}`"))]
  Serialize {
    backtrace: Option<Backtrace>,
    command: &'static str,
    source: serde_json::Error,
  },
  #[snafu(display("failed to spawn pi `{program}`"))]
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
  #[snafu(display("unknown mode"))]
  UnknownMode { backtrace: Option<Backtrace> },
  #[snafu(display("failed to write to pi"))]
  Write {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
}

impl Error {
  pub(crate) fn missing(&self) -> bool {
    matches!(
      self,
      Self::Spawn { source, .. } if source.kind() == io::ErrorKind::NotFound,
    )
  }
}
