use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(transparent)]
  Acp {
    backtrace: Option<Backtrace>,
    source: mikage_acp::Error,
  },
  #[snafu(display("approval `{id}` has no live permission request"))]
  ApprovalNotLive {
    backtrace: Option<Backtrace>,
    id: ApprovalId,
  },
  #[snafu(display("failed to create data directory `{path}`"))]
  DataDirectory {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(transparent)]
  Git {
    backtrace: Option<Backtrace>,
    source: mikage_git::Error,
  },
  #[snafu(transparent)]
  Harness {
    backtrace: Option<Backtrace>,
    source: mikage_harness::Error,
  },
  #[snafu(display("harness `{name}` not found"))]
  HarnessNotFound {
    backtrace: Option<Backtrace>,
    name: HarnessName,
  },
  #[snafu(display("failed to create log file `{path}`"))]
  LogCreate {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("session `{id}` is not live"))]
  SessionNotLive {
    backtrace: Option<Backtrace>,
    id: SessionId,
  },
  #[snafu(transparent)]
  Store {
    backtrace: Option<Backtrace>,
    source: mikage_store::Error,
  },
  #[snafu(display("task `{id}` not found"))]
  TaskNotFound {
    backtrace: Option<Backtrace>,
    id: TaskId,
  },
}
