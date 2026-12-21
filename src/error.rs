use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum Error {
  #[snafu(transparent)]
  Attachment {
    backtrace: Option<Backtrace>,
    source: AttachmentError,
  },
  #[snafu(display("automation `{id}` not found"))]
  AutomationNotFound {
    backtrace: Option<Backtrace>,
    id: AutomationId,
  },
  #[snafu(transparent)]
  Client {
    backtrace: Option<Backtrace>,
    source: mikage_client::Error,
  },
  #[snafu(display("{message}"))]
  CommitFailed {
    backtrace: Option<Backtrace>,
    message: String,
  },
  #[snafu(display(
    "`{path}` is no longer read: import it with `mikage config import \
     {path}`, then remove it"
  ))]
  ConfigLegacy {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
  },
  #[snafu(display("failed to parse `{path}`"))]
  ConfigParse {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: toml::de::Error,
  },
  #[snafu(display("failed to read `{path}`"))]
  ConfigRead {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("connection to server closed"))]
  ConnectionClosed { backtrace: Option<Backtrace> },
  #[snafu(display("failed to get current directory"))]
  CurrentDir {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("current directory is not valid UTF-8"))]
  CurrentDirUtf8 {
    backtrace: Option<Backtrace>,
    source: camino::FromPathBufError,
  },
  #[snafu(display("failed to get current executable"))]
  CurrentExe {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("current executable path is not valid UTF-8"))]
  CurrentExeUtf8 {
    backtrace: Option<Backtrace>,
    source: camino::FromPathBufError,
  },
  #[snafu(display("failed to determine data directory"))]
  DataDir { backtrace: Option<Backtrace> },
  #[snafu(display("data directory is not valid UTF-8"))]
  DataDirUtf8 {
    backtrace: Option<Backtrace>,
    source: camino::FromPathBufError,
  },
  #[snafu(display("failed to fingerprint `{path}`"))]
  Fingerprint {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display(
    "harness `{harness}` in `{path}` is not built in and has no `program`"
  ))]
  ImportProgram {
    backtrace: Option<Backtrace>,
    harness: HarnessName,
    path: Utf8PathBuf,
  },
  #[snafu(transparent)]
  Mcp {
    backtrace: Option<Backtrace>,
    source: mikage_mcp::Error,
  },
  #[snafu(display("`{name}` is not set"))]
  McpEnvironment {
    backtrace: Option<Backtrace>,
    name: &'static str,
  },
  #[snafu(transparent)]
  Orchestration {
    backtrace: Option<Backtrace>,
    source: mikage_orchestration::Error,
  },
  #[snafu(display("failed to start harness process group"))]
  ProcessGroup {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("project `{id}` not found"))]
  ProjectNotFound {
    backtrace: Option<Backtrace>,
    id: ProjectId,
  },
  #[snafu(display("project `{project}` not found"))]
  ProjectUnknown {
    backtrace: Option<Backtrace>,
    project: String,
  },
  #[snafu(display("thread `{thread}` has no run `{id}`"))]
  RunNotFound {
    backtrace: Option<Backtrace>,
    id: RunId,
    thread: ThreadId,
  },
  #[snafu(display("failed to start async runtime"))]
  Runtime {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(transparent)]
  Server {
    backtrace: Option<Backtrace>,
    source: mikage_server::Error,
  },
  #[snafu(display("setting `{key}` has no value"))]
  SettingUnset {
    backtrace: Option<Backtrace>,
    key: SettingKey,
  },
  #[snafu(display("failed to listen for interrupt signal"))]
  Signal {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(transparent)]
  State {
    backtrace: Option<Backtrace>,
    source: StateError,
  },
  #[snafu(display("failed to read from standard input"))]
  Stdin {
    backtrace: Option<Backtrace>,
    source: io::Error,
  },
  #[snafu(display("thread `{id}` has no running run"))]
  ThreadIdle {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` has no pending approval"))]
  ThreadNoApproval {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` not found"))]
  ThreadNotFound {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
}
