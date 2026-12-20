use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("approval `{id}` has no live permission request"))]
  ApprovalNotLive {
    backtrace: Option<Backtrace>,
    id: ApprovalId,
  },
  #[snafu(display("attachment `{attachment}` is not a file"))]
  AttachmentNotFound {
    attachment: Attachment,
    backtrace: Option<Backtrace>,
  },
  #[snafu(display("automation `{id}` not found"))]
  AutomationNotFound {
    backtrace: Option<Backtrace>,
    id: AutomationId,
  },
  #[snafu(display("no branch or commit named `{base}`"))]
  BaseNotFound {
    backtrace: Option<Backtrace>,
    base: String,
  },
  #[snafu(display("failed to create data directory `{path}`"))]
  DataDirectory {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("threads may delegate at most {max} levels deep"))]
  DelegationDepth {
    backtrace: Option<Backtrace>,
    max: usize,
  },
  #[snafu(display("thread `{thread}` already has {max} running tasks"))]
  DelegationLimit {
    backtrace: Option<Backtrace>,
    max: usize,
    thread: ThreadId,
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
  #[snafu(display("harness `{name}` is disabled"))]
  HarnessDisabled {
    backtrace: Option<Backtrace>,
    name: HarnessName,
  },
  #[snafu(display("thread `{thread}` uses harness `{harness}`"))]
  HarnessLocked {
    backtrace: Option<Backtrace>,
    harness: HarnessName,
    thread: ThreadId,
  },
  #[snafu(display("harness `{name}` not found"))]
  HarnessNotFound {
    backtrace: Option<Backtrace>,
    name: HarnessName,
  },
  #[snafu(display("no common commit between `{base}` and HEAD"))]
  MergeBaseNotFound {
    backtrace: Option<Backtrace>,
    base: String,
  },
  #[snafu(display("thread `{id}` has no remote to push to"))]
  NoRemote {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("no changes to commit in `{path}`"))]
  NothingToCommit {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
  },
  #[snafu(display("path is not valid UTF-8"))]
  PathUtf8 {
    backtrace: Option<Backtrace>,
    source: FromUtf8Error,
  },
  #[snafu(display("project `{id}` not found"))]
  ProjectNotFound {
    backtrace: Option<Backtrace>,
    id: ProjectId,
  },
  #[snafu(transparent)]
  Provider {
    backtrace: Option<Backtrace>,
    source: mikage_provider::Error,
  },
  #[snafu(display("failed to deserialize command receipt"))]
  ReceiptDeserialize {
    backtrace: Option<Backtrace>,
    source: serde_json::Error,
  },
  #[snafu(display("git repository at `{path}` has no worktree"))]
  RepositoryBare {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
  },
  #[snafu(display("failed to open git repository: {source}"))]
  RepositoryOpen {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: gix::Error,
  },
  #[snafu(display("failed to read git repository at `{path}`: {source}"))]
  RepositoryRead {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: gix::Error,
  },
  #[snafu(display("failed to resolve repository root `{}`", path.display()))]
  RepositoryRoot {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(display("git task failed"))]
  RepositoryTask {
    backtrace: Option<Backtrace>,
    source: tokio::task::JoinError,
  },
  #[snafu(display("failed to write to git repository at `{path}`: {source}"))]
  RepositoryWrite {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: gix::Error,
  },
  #[snafu(display("repository root is not valid UTF-8"))]
  RootUtf8 {
    backtrace: Option<Backtrace>,
    source: camino::FromPathBufError,
  },
  #[snafu(display("run `{id}` has no checkpoint"))]
  RunNoCheckpoint {
    backtrace: Option<Backtrace>,
    id: RunId,
  },
  #[snafu(display("run `{id}` has no turn diff"))]
  RunNoTurnDiff {
    backtrace: Option<Backtrace>,
    id: RunId,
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
  #[snafu(display("run `{run}` is not in thread `{thread}`"))]
  RunThread {
    backtrace: Option<Backtrace>,
    run: RunId,
    thread: ThreadId,
  },
  #[snafu(display("schedule has no run in the future"))]
  ScheduleExpired { backtrace: Option<Backtrace> },
  #[snafu(display("session `{id}` is not live"))]
  SessionNotLive {
    backtrace: Option<Backtrace>,
    id: SessionId,
  },
  #[snafu(display("setup command `{command}` failed with {status}\n{output}"))]
  SetupCommand {
    backtrace: Option<Backtrace>,
    command: String,
    output: String,
    status: process::ExitStatus,
  },
  #[snafu(display("failed to parse `{path}`"))]
  SetupParse {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: toml::de::Error,
  },
  #[snafu(display("failed to read `{path}`"))]
  SetupRead {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to run setup command `{command}`"))]
  SetupSpawn {
    backtrace: Option<Backtrace>,
    command: String,
    source: io::Error,
  },
  #[snafu(display("harness `{harness}` has no sign-in method `{method}`"))]
  SignInMethodNotFound {
    backtrace: Option<Backtrace>,
    harness: HarnessName,
    method: String,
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
  #[snafu(display(
    "`{harness}` did not reply with one summary per group of steps of run `{run}`"
  ))]
  SummaryReply {
    backtrace: Option<Backtrace>,
    harness: HarnessName,
    run: RunId,
  },
  #[snafu(display("task `{id}` not found"))]
  TaskNotFound {
    backtrace: Option<Backtrace>,
    id: TaskId,
  },
  #[snafu(display("thread `{id}` has not started a session yet"))]
  ThreadNoHarness {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` not found"))]
  ThreadNotFound {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` has a running run"))]
  ThreadRunning {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("reply `{reply}` has no usable title"))]
  TitleInvalid {
    backtrace: Option<Backtrace>,
    reply: String,
  },
  #[snafu(display("worktree for thread `{id}` failed: {message}"))]
  WorktreeFailed {
    backtrace: Option<Backtrace>,
    id: ThreadId,
    message: String,
  },
  #[snafu(display("failed to read `{}`", path.display()))]
  WorktreeFile {
    backtrace: Option<Backtrace>,
    path: PathBuf,
    source: io::Error,
  },
  #[snafu(display(
    "thread `{id}` shares its worktree with a queued or running run"
  ))]
  WorktreeShared {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
}
