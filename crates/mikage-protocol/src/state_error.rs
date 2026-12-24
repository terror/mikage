use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum StateError {
  #[snafu(display("approval `{id}` already exists"))]
  ApprovalExists {
    backtrace: Option<Backtrace>,
    id: ApprovalId,
  },
  #[snafu(display("approval `{id}` expired"))]
  ApprovalExpired {
    backtrace: Option<Backtrace>,
    id: ApprovalId,
  },
  #[snafu(display("approval `{id}` does not take an answer"))]
  ApprovalInput {
    backtrace: Option<Backtrace>,
    id: ApprovalId,
  },
  #[snafu(display("approval `{id}` not found"))]
  ApprovalNotFound {
    backtrace: Option<Backtrace>,
    id: ApprovalId,
  },
  #[snafu(display("approval `{id}` has no option `{option}`"))]
  ApprovalOptionNotFound {
    backtrace: Option<Backtrace>,
    id: ApprovalId,
    option: String,
  },
  #[snafu(display("approval `{id}` is pending outside a running run"))]
  ApprovalOrphaned {
    backtrace: Option<Backtrace>,
    id: ApprovalId,
  },
  #[snafu(display("approval `{id}` already resolved"))]
  ApprovalResolved {
    backtrace: Option<Backtrace>,
    id: ApprovalId,
  },
  #[snafu(display("automation `{id}` already exists"))]
  AutomationExists {
    backtrace: Option<Backtrace>,
    id: AutomationId,
  },
  #[snafu(display("automation `{id}` not found"))]
  AutomationNotFound {
    backtrace: Option<Backtrace>,
    id: AutomationId,
  },
  #[snafu(display("automation `{id}` is not paused"))]
  AutomationNotPaused {
    backtrace: Option<Backtrace>,
    id: AutomationId,
  },
  #[snafu(display("automation `{id}` is already paused"))]
  AutomationPaused {
    backtrace: Option<Backtrace>,
    id: AutomationId,
  },
  #[snafu(display("automation `{id}` prompt is empty"))]
  AutomationPromptEmpty {
    backtrace: Option<Backtrace>,
    id: AutomationId,
  },
  #[snafu(display("automation `{id}` title is empty"))]
  AutomationTitleEmpty {
    backtrace: Option<Backtrace>,
    id: AutomationId,
  },
  #[snafu(display("cleanup `{id}` not found"))]
  CleanupNotFound {
    backtrace: Option<Backtrace>,
    id: CleanupId,
  },
  #[snafu(display("cleanup `{id}` is not waiting on thread `{thread}`"))]
  CleanupNotPending {
    backtrace: Option<Backtrace>,
    id: CleanupId,
    thread: ThreadId,
  },
  #[snafu(display("cleanup `{id}` is still running"))]
  CleanupRunning {
    backtrace: Option<Backtrace>,
    id: CleanupId,
  },
  #[snafu(display("clone `{id}` already exists"))]
  CloneExists {
    backtrace: Option<Backtrace>,
    id: CloneId,
  },
  #[snafu(display("clone `{id}` not found"))]
  CloneNotFound {
    backtrace: Option<Backtrace>,
    id: CloneId,
  },
  #[snafu(display("clone `{id}` is not running"))]
  CloneNotRunning {
    backtrace: Option<Backtrace>,
    id: CloneId,
  },
  #[snafu(display("a repository is already being cloned into `{root}`"))]
  CloneRootTaken {
    backtrace: Option<Backtrace>,
    root: Utf8PathBuf,
  },
  #[snafu(display("command cannot be decided from the state alone"))]
  CommandUndecided { backtrace: Option<Backtrace> },
  #[snafu(display("thread `{id}` has no commit in progress"))]
  CommitNotPending {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` already has a commit in progress"))]
  CommitPending {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("run `{run}` has no item before index {index}"))]
  ItemIndex {
    backtrace: Option<Backtrace>,
    index: usize,
    run: RunId,
  },
  #[snafu(display(
    "setting `{key}` cannot be set while `{other}` is: an MCP server has \
     a command or a URL, not both"
  ))]
  McpTransport {
    backtrace: Option<Backtrace>,
    key: SettingKey,
    other: SettingKey,
  },
  #[snafu(display("project `{id}` already exists"))]
  ProjectExists {
    backtrace: Option<Backtrace>,
    id: ProjectId,
  },
  #[snafu(display("project `{id}` still has threads or automations"))]
  ProjectNotEmpty {
    backtrace: Option<Backtrace>,
    id: ProjectId,
  },
  #[snafu(display("project `{id}` not found"))]
  ProjectNotFound {
    backtrace: Option<Backtrace>,
    id: ProjectId,
  },
  #[snafu(display("project already exists at `{root}`"))]
  ProjectRootExists {
    backtrace: Option<Backtrace>,
    root: Utf8PathBuf,
  },
  #[snafu(display("thread `{id}` has no pull request"))]
  PullRequestNotFound {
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
  #[snafu(display("thread `{id}` queue is already paused"))]
  QueuePaused {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("run `{id}` is not finished"))]
  RunActive {
    backtrace: Option<Backtrace>,
    id: RunId,
  },
  #[snafu(display("run `{id}` already has an end checkpoint"))]
  RunDiffed {
    backtrace: Option<Backtrace>,
    id: RunId,
  },
  #[snafu(display("run `{id}` already exists"))]
  RunExists {
    backtrace: Option<Backtrace>,
    id: RunId,
  },
  #[snafu(display("run `{id}` already finished"))]
  RunFinished {
    backtrace: Option<Backtrace>,
    id: RunId,
  },
  #[snafu(display("run `{id}` starts a new session"))]
  RunFresh {
    backtrace: Option<Backtrace>,
    id: RunId,
  },
  #[snafu(display("run `{id}` cannot move before run `{before}`"))]
  RunMove {
    backtrace: Option<Backtrace>,
    before: RunId,
    id: RunId,
  },
  #[snafu(display("run `{id}` has no checkpoint"))]
  RunNoCheckpoint {
    backtrace: Option<Backtrace>,
    id: RunId,
  },
  #[snafu(display("run `{id}` not found"))]
  RunNotFound {
    backtrace: Option<Backtrace>,
    id: RunId,
  },
  #[snafu(display("run `{id}` is not queued"))]
  RunNotQueued {
    backtrace: Option<Backtrace>,
    id: RunId,
  },
  #[snafu(display("run `{id}` is already rewound"))]
  RunRewound {
    backtrace: Option<Backtrace>,
    id: RunId,
  },
  #[snafu(display("run `{id}` is steering the running run"))]
  RunSteering {
    backtrace: Option<Backtrace>,
    id: RunId,
  },
  #[snafu(display("run `{id}` is already a steer"))]
  RunSteers {
    backtrace: Option<Backtrace>,
    id: RunId,
  },
  #[snafu(display("run `{id}` ended with an unsettled item"))]
  RunUnsettled {
    backtrace: Option<Backtrace>,
    id: RunId,
  },
  #[snafu(display("scratch project `{id}` already exists"))]
  ScratchExists {
    backtrace: Option<Backtrace>,
    id: ProjectId,
  },
  #[snafu(display("session `{id}` has a running run"))]
  SessionBusy {
    backtrace: Option<Backtrace>,
    id: SessionId,
  },
  #[snafu(display("session `{id}` already ended"))]
  SessionEnded {
    backtrace: Option<Backtrace>,
    id: SessionId,
  },
  #[snafu(display("session `{id}` already exists"))]
  SessionExists {
    backtrace: Option<Backtrace>,
    id: SessionId,
  },
  #[snafu(display("session `{id}` not found"))]
  SessionNotFound {
    backtrace: Option<Backtrace>,
    id: SessionId,
  },
  #[snafu(display("session `{session}` does not belong to thread `{thread}`"))]
  SessionThread {
    backtrace: Option<Backtrace>,
    session: SessionId,
    thread: ThreadId,
  },
  #[snafu(display(
    "setting `{key}` must be {}, not `{value}`",
    key.definition().kind,
  ))]
  SettingInvalid {
    backtrace: Option<Backtrace>,
    key: SettingKey,
    value: SettingValue,
  },
  #[snafu(display("setting `{key}` cannot be set in scope `{scope}`"))]
  SettingScope {
    backtrace: Option<Backtrace>,
    key: SettingKey,
    scope: Scope,
  },
  #[snafu(display(
    "run `{run}` has no finished group of steps at item {first}"
  ))]
  StepsOpen {
    backtrace: Option<Backtrace>,
    first: usize,
    run: RunId,
  },
  #[snafu(display(
    "suggestion after run `{run}` must have 1 to {max} characters"
  ))]
  SuggestionLength {
    backtrace: Option<Backtrace>,
    max: usize,
    run: RunId,
  },
  #[snafu(display("run `{run}` takes no suggestion"))]
  SuggestionRefused {
    backtrace: Option<Backtrace>,
    run: RunId,
  },
  #[snafu(display("summary of run `{run}` must have 1 to {max} characters"))]
  SummaryLength {
    backtrace: Option<Backtrace>,
    max: usize,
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
  #[snafu(display("task `{id}` already exists"))]
  TaskExists {
    backtrace: Option<Backtrace>,
    id: TaskId,
  },
  #[snafu(display("task `{id}` already ended"))]
  TaskFinished {
    backtrace: Option<Backtrace>,
    id: TaskId,
  },
  #[snafu(display("task `{id}` not found"))]
  TaskNotFound {
    backtrace: Option<Backtrace>,
    id: TaskId,
  },
  #[snafu(display("thread `{id}` is already archived"))]
  ThreadArchived {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` has more than one running run"))]
  ThreadBusy {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` is closed"))]
  ThreadClosed {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` already exists"))]
  ThreadExists {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` has no parent"))]
  ThreadNoParent {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` is not archived"))]
  ThreadNotArchived {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` already has a conversation"))]
  ThreadNotEmpty {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` not found"))]
  ThreadNotFound {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` is not at a usage limit that resets"))]
  ThreadNotLimited {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` is not pinned"))]
  ThreadNotPinned {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` is not snoozed"))]
  ThreadNotSnoozed {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` has not started"))]
  ThreadNotStarted {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` is open"))]
  ThreadOpen {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` is already pinned"))]
  ThreadPinned {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{thread}` is not in project `{project}`"))]
  ThreadProject {
    backtrace: Option<Backtrace>,
    project: ProjectId,
    thread: ThreadId,
  },
  #[snafu(display("thread `{id}` was renamed"))]
  ThreadRenamed {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` has a queued or running run"))]
  ThreadRunning {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` has more than one running session"))]
  ThreadSessions {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` has running sessions"))]
  ThreadSessionsRunning {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` title is empty"))]
  ThreadTitleEmpty {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` is already unread"))]
  ThreadUnread {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display(
    "`{path}` is a project's folder, so its files cannot be rewound"
  ))]
  WorktreeCheckout {
    backtrace: Option<Backtrace>,
    path: Utf8PathBuf,
  },
  #[snafu(display("thread `{id}` has no worktree being added"))]
  WorktreeNotAdding {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` has no failed worktree"))]
  WorktreeNotFailed {
    backtrace: Option<Backtrace>,
    id: ThreadId,
  },
  #[snafu(display("thread `{id}` has no ready worktree"))]
  WorktreeNotReady {
    backtrace: Option<Backtrace>,
    id: ThreadId,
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
