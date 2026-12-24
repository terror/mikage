use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display("approval `{id}` has no live permission request"))]
  ApprovalNotLive {
    backtrace: Option<Backtrace>,
    id: ApprovalId,
  },
  #[snafu(transparent)]
  Attachment {
    backtrace: Option<Backtrace>,
    source: AttachmentRefusal,
  },
  #[snafu(display("attachment `{attachment}` is not a file"))]
  AttachmentNotFound {
    attachment: Attachment,
    backtrace: Option<Backtrace>,
  },
  #[snafu(display("no branch or commit named `{base}`"))]
  BaseNotFound {
    backtrace: Option<Backtrace>,
    base: String,
  },
  #[snafu(display(
    "`{branch}` is the default branch of `{path}`: commit to it from the app \
     or with `mikage thread commit --branch {branch}`"
  ))]
  BranchDefault {
    backtrace: Option<Backtrace>,
    branch: String,
    path: Utf8PathBuf,
  },
  #[snafu(display(
    "`{path}` is no longer on `{branch}`: nothing was committed"
  ))]
  BranchMoved {
    backtrace: Option<Backtrace>,
    branch: String,
    path: Utf8PathBuf,
  },
  #[snafu(display(
    "`{path}` is not on a branch: switch to one before committing"
  ))]
  CheckoutDetached {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
  },
  #[snafu(display(
    "`{path}` is in the middle of a {operation}: finish or abort it before \
     committing"
  ))]
  CheckoutInProgress {
    backtrace: Option<Backtrace>,
    operation: &'static str,
    path: Utf8PathBuf,
  },
  #[snafu(display("a thread without a project needs a new worktree"))]
  CheckoutScratch { backtrace: Option<Backtrace> },
  #[snafu(display(
    "no worktree cleanup rule is on: turn one on in Settings → Worktrees"
  ))]
  CleanupOff { backtrace: Option<Backtrace> },
  #[snafu(display("failed to remove the unfinished clone at `{path}`"))]
  CloneClear {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to clone `{from}` to `{to}`"))]
  ClonePathFailed {
    backtrace: Option<Backtrace>,
    from: Utf8PathBuf,
    source: io::Error,
    to: Utf8PathBuf,
  },
  #[snafu(display("clone path `{path}` is not a path inside the project"))]
  ClonePathInvalid {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
  },
  #[snafu(display(
    "`{url}` cannot be cloned: only https, ssh and git URLs are allowed"
  ))]
  CloneTransport {
    backtrace: Option<Backtrace>,
    url: CloneUrl,
  },
  #[snafu(display("failed to invoke `{command}`"))]
  CommandInvoke {
    backtrace: Option<Backtrace>,
    command: String,
    source: io::Error,
  },
  #[snafu(display("`{command}` failed: {stderr}"))]
  CommandStatus {
    backtrace: Option<Backtrace>,
    command: String,
    stderr: String,
  },
  #[snafu(display("`{command}` output is not valid UTF-8"))]
  CommandUtf8 {
    backtrace: Option<Backtrace>,
    command: String,
    source: FromUtf8Error,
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
  #[snafu(display("failed to read disk usage of `{path}`"))]
  Disk {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("no file `{file}` to commit in `{path}`"))]
  FileGone {
    backtrace: Option<Backtrace>,
    file: String,
    path: Utf8PathBuf,
  },
  #[snafu(display("`{path}` already exists and is not empty"))]
  FolderNotEmpty {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
  },
  #[snafu(display("failed to read `{path}`"))]
  FolderRead {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display(
    "thread `{thread}` already has {max} open forks made by its agent: settle \
     one before forking again"
  ))]
  ForkLimit {
    backtrace: Option<Backtrace>,
    max: usize,
    thread: ThreadId,
  },
  #[snafu(display("no enabled harness can generate text"))]
  GeneratorMissing { backtrace: Option<Backtrace> },
  #[snafu(transparent)]
  Git {
    backtrace: Option<Backtrace>,
    #[snafu(source(from(gix::Error, GitError::from)))]
    source: GitError,
  },
  #[snafu(display("failed to parse `gh` output `{output}`"))]
  GitHubJson {
    backtrace: Option<Backtrace>,
    output: String,
    source: serde_json::Error,
  },
  #[snafu(display(
    "GitHub is not available on this server: Install the GitHub command-line \
     tool (`gh`) via https://cli.github.com/ or your package manager (for \
     example `brew install gh`)."
  ))]
  GitHubMissing { backtrace: Option<Backtrace> },
  #[snafu(display(
    "Remote `{remote}` (`{url}`) is not on GitHub. No pull request was \
     opened."
  ))]
  GitHubRemote {
    backtrace: Option<Backtrace>,
    remote: String,
    url: String,
  },
  #[snafu(display(
    "GitHub is not authenticated on this server. Sign in or configure \
     credentials using the `gh` tool on the server host to enable change \
     request features."
  ))]
  GitHubUnauthenticated { backtrace: Option<Backtrace> },
  #[snafu(display("harness `{name}` is built in"))]
  HarnessBuiltIn {
    backtrace: Option<Backtrace>,
    name: HarnessName,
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
  #[snafu(display("harness `{name}` is not built in"))]
  HarnessNotBuiltIn {
    backtrace: Option<Backtrace>,
    name: String,
  },
  #[snafu(display("harness `{name}` not found"))]
  HarnessNotFound {
    backtrace: Option<Backtrace>,
    name: HarnessName,
  },
  #[snafu(display("the home directory is unknown"))]
  HomeMissing { backtrace: Option<Backtrace> },
  #[snafu(display("failed to read machine usage"))]
  Machine {
    backtrace: Option<Backtrace>,
    source: sysinfo::Error,
  },
  #[snafu(display("no common commit between `{base}` and HEAD"))]
  MergeBaseNotFound {
    backtrace: Option<Backtrace>,
    base: String,
  },
  #[snafu(display("choose at least one file to commit"))]
  NoFilesChosen { backtrace: Option<Backtrace> },
  #[snafu(display("thread `{id}` has no remote to push to"))]
  NoRemote {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display(
    "Current branch has no upstream configured. Push with upstream first."
  ))]
  NoUpstream { backtrace: Option<Backtrace> },
  #[snafu(display("thread `{id}` is not at a usage limit"))]
  NotLimited {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` is not set to resume at a reset"))]
  NotResuming {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("no changes to commit in `{path}`"))]
  NothingToCommit {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
  },
  #[snafu(display("thread `{id}` has no finished run to fork"))]
  NothingToFork {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("`{path}` is not an absolute path"))]
  PathRelative {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
  },
  #[snafu(display("path is not valid UTF-8"))]
  PathUtf8 {
    backtrace: Option<Backtrace>,
    source: FromUtf8Error,
  },
  #[snafu(display("failed to parse `{path}`"))]
  ProjectFileParse {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: toml::de::Error,
  },
  #[snafu(display("failed to read `{path}`"))]
  ProjectFileRead {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display(
    "project `{id}` has threads or automations: remove it with force to \
     delete them"
  ))]
  ProjectNotEmpty {
    backtrace: Option<Backtrace>,
    id: ProjectId,
  },
  #[snafu(display("prompt is empty"))]
  PromptEmpty { backtrace: Option<Backtrace> },
  #[snafu(transparent)]
  PromptText {
    backtrace: Option<Backtrace>,
    source: PromptTextError,
  },
  #[snafu(transparent)]
  Provider {
    backtrace: Option<Backtrace>,
    source: mikage_provider::Error,
  },
  #[snafu(display(
    "Branch has diverged from upstream. Rebase or merge first."
  ))]
  PullDiverged { backtrace: Option<Backtrace> },
  #[snafu(display(
    "Cannot create a pull request from `{branch}`, the default branch."
  ))]
  PullRequestDefault {
    backtrace: Option<Backtrace>,
    branch: String,
  },
  #[snafu(display("Cannot create a pull request from detached HEAD."))]
  PullRequestDetached {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display(
    "`gh pr create` finished, but `gh pr view` found no open pull request \
     in `{worktree}`"
  ))]
  PullRequestMissing {
    backtrace: Option<Backtrace>,
    worktree: Utf8PathBuf,
  },
  #[snafu(display(
    r#"Add an "origin" remote before creating a pull request."#
  ))]
  PullRequestNoRemote {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display(
    "A run is queued or running in this worktree. Pull when it finishes."
  ))]
  PullRunning {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("Commit or discard your changes before pulling."))]
  PullUncommitted { backtrace: Option<Backtrace> },
  #[snafu(display("thread `{id}` queue is not paused"))]
  QueueNotPaused {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("failed to deserialize command receipt"))]
  ReceiptDeserialize {
    backtrace: Option<Backtrace>,
    source: serde_json::Error,
  },
  #[snafu(display("failed to use git repository at `{path}`"))]
  Repository {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    #[snafu(source(from(Error, Box::new)))]
    source: Box<Error>,
  },
  #[snafu(display("git repository has no worktree"))]
  RepositoryBare { backtrace: Option<Backtrace> },
  #[snafu(display(
    "git repository `{path}` has no commits: commit once before opening it"
  ))]
  RepositoryEmpty {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
  },
  #[snafu(display("failed to open git repository"))]
  RepositoryOpen {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    #[snafu(source(from(gix::Error, GitError::from)))]
    source: GitError,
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
  #[snafu(display("usage limit of thread `{id}` has no reset time"))]
  ResetUnknown {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("failed to rewind the files: {message}"))]
  Rewind {
    backtrace: Option<Backtrace>,
    message: String,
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
  #[snafu(display("run `{id}` is not running"))]
  RunNotRunning {
    backtrace: Option<Backtrace>,
    id: RunId,
  },
  #[snafu(display("run `{id}` is already rewound"))]
  RunRewound {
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
  #[snafu(display("invalid secret owner `{owner}`"))]
  SecretOwner {
    backtrace: Option<Backtrace>,
    owner: String,
  },
  #[snafu(display("failed to access secrets at `{path}`"))]
  SecretsIo {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display("failed to parse secrets at `{path}`"))]
  SecretsParse {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: serde_json::Error,
  },
  #[snafu(display("failed to serialize secrets"))]
  SecretsSerialize {
    backtrace: Option<Backtrace>,
    source: serde_json::Error,
  },
  #[snafu(display("session start for thread `{thread}` was abandoned"))]
  SessionAbandoned {
    backtrace: Option<Backtrace>,
    thread: ThreadId,
  },
  #[snafu(display("session `{id}` is not live"))]
  SessionNotLive {
    backtrace: Option<Backtrace>,
    id: SessionId,
  },
  #[snafu(display("setting `{key}` takes the secret as text"))]
  SettingSecret {
    backtrace: Option<Backtrace>,
    key: SettingKey,
  },
  #[snafu(display("setup command `{command}` failed with {status}\n{output}"))]
  SetupFailed {
    backtrace: Option<Backtrace>,
    command: String,
    output: String,
    status: process::ExitStatus,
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
  #[snafu(display(
    "A git action is in progress in this worktree. Switch branches when it \
     finishes."
  ))]
  SwitchCommitting {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display(
    "A run is queued or running in this worktree. Switch branches when it \
     finishes."
  ))]
  SwitchRunning {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display(
    "Your local changes would be overwritten by switching branches. Commit, \
     stash, or discard them, then switch again."
  ))]
  SwitchUncommitted { backtrace: Option<Backtrace> },
  #[snafu(display("thread `{id}` has not started a session yet"))]
  ThreadNoHarness {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` has not started"))]
  ThreadNotStarted {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` has a running run"))]
  ThreadRunning {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("`{command}` did not finish within {timeout:?}"))]
  Timeout {
    backtrace: Option<Backtrace>,
    command: String,
    timeout: Duration,
  },
  #[snafu(display("reply `{reply}` has no usable title"))]
  TitleInvalid {
    backtrace: Option<Backtrace>,
    reply: String,
  },
  #[snafu(display("worktree for thread `{id}` failed: setup was cancelled"))]
  WorktreeCancelled {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("failed to remove the unfinished worktree at `{path}`"))]
  WorktreeClear {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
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
  #[snafu(display("failed to move the files left at `{path}`"))]
  WorktreeLeftovers {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
    source: io::Error,
  },
  #[snafu(display(
    "`{path}` is a project's folder or not a worktree mikage made, so its \
     files cannot be rewound"
  ))]
  WorktreeNotOwned {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
  },
  #[snafu(display("thread `{id}` has no ready worktree"))]
  WorktreeNotReady {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("`{path}` is outside the worktree"))]
  WorktreePathOutside {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
  },
  #[snafu(display(
    "`{path}` is a directory or special file, not a regular file"
  ))]
  WorktreePathSpecial {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
  },
  #[snafu(display(
    "thread `{id}` shares its worktree with a queued or running run"
  ))]
  WorktreeShared {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display(
    "thread `{id}` shares its worktree with a side chat, so its files cannot \
     be restored; delete the side chat or rewind only the conversation"
  ))]
  WorktreeSideChat {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
}
