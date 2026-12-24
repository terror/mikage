use super::*;

#[skip_serializing_none]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, VariantNames)]
#[serde(rename_all = "kebab-case", tag = "type")]
#[strum(serialize_all = "kebab-case")]
pub enum Event {
  ApprovalExpired {
    id: ApprovalId,
    reason: String,
  },
  ApprovalRequested {
    #[serde(default, skip_serializing_if = "ToolDetail::is_empty")]
    detail: ToolDetail,
    id: ApprovalId,
    input: bool,
    options: Vec<ApprovalOption>,
    session: SessionId,
    title: String,
  },
  ApprovalResolved {
    id: ApprovalId,
    response: ApprovalResponse,
  },
  AutomationCreated {
    id: AutomationId,
    next: Option<Timestamp>,
    spec: AutomationSpec,
    thread: Option<ThreadId>,
  },
  AutomationDeleted {
    id: AutomationId,
  },
  AutomationPaused {
    id: AutomationId,
  },
  AutomationResumed {
    id: AutomationId,
    next: Option<Timestamp>,
  },
  AutomationSkipped {
    id: AutomationId,
    next: Option<Timestamp>,
    reason: String,
  },
  AutomationThreaded {
    id: AutomationId,
    thread: ThreadId,
  },
  AutomationTriggered {
    id: AutomationId,
    next: Option<Timestamp>,
    run: RunId,
    thread: ThreadId,
  },
  AutomationUpdated {
    id: AutomationId,
    next: Option<Timestamp>,
    spec: AutomationSpec,
  },
  CleanupStarted {
    entries: Vec<CleanupEntry>,
    id: CleanupId,
    threads: Vec<ThreadId>,
  },
  CloneCancelled {
    id: CloneId,
  },
  CloneFailed {
    id: CloneId,
    message: String,
  },
  CloneFinished {
    id: CloneId,
    project: ProjectId,
  },
  CloneProgressed {
    id: CloneId,
    percent: Option<u8>,
    stage: CloneStage,
  },
  CloneStarted {
    id: CloneId,
    root: Utf8PathBuf,
    url: CloneUrl,
  },
  HarnessProbed {
    harness: HarnessName,
    probe: Probe,
  },
  HarnessRemoved {
    harness: HarnessName,
  },
  ItemUpdated {
    index: usize,
    item: Item,
    run: RunId,
  },
  ProjectCreated {
    id: ProjectId,
    name: String,
    root: Utf8PathBuf,
  },
  ProjectRemoved {
    id: ProjectId,
  },
  PromptSuggested {
    prompt: String,
    run: RunId,
  },
  PullRequestChanged {
    status: PullRequestStatus,
    thread: ThreadId,
  },
  PullRequestOpened {
    pull_request: PullRequest,
    thread: ThreadId,
  },
  QueuePaused {
    thread: ThreadId,
  },
  QueueResumed {
    thread: ThreadId,
  },
  QueueResuming {
    at: Timestamp,
    thread: ThreadId,
  },
  QuotaUpdated {
    at: Timestamp,
    quota: Quota,
    session: SessionId,
  },
  RunCancelled {
    id: RunId,
  },
  RunCheckpointed {
    checkpoint: String,
    id: RunId,
  },
  RunCompleted {
    id: RunId,
    stop_reason: StopReason,
    #[serde(default, skip_serializing_if = "Transcript::is_empty")]
    transcript: Transcript,
  },
  RunDiffed {
    checkpoint: String,
    files: Vec<FileChange>,
    id: RunId,
  },
  RunEdited {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    attachments: Vec<Attachment>,
    id: RunId,
    prompt: String,
  },
  RunFailed {
    id: RunId,
    message: String,
    #[serde(default, skip_serializing_if = "Transcript::is_empty")]
    transcript: Transcript,
  },
  RunLimited {
    id: RunId,
    message: String,
    resets: Option<Timestamp>,
    #[serde(default, skip_serializing_if = "Transcript::is_empty")]
    transcript: Transcript,
  },
  RunMoved {
    before: Option<RunId>,
    id: RunId,
  },
  RunQueued {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    attachments: Vec<Attachment>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    fresh: bool,
    id: RunId,
    #[serde(default, skip_serializing_if = "Origin::is_user")]
    origin: Origin,
    prompt: String,
    steer: bool,
    thread: ThreadId,
  },
  RunStarted {
    id: RunId,
    prompt: String,
    session: SessionId,
  },
  RunSteered {
    id: RunId,
  },
  ScratchCreated {
    id: ProjectId,
    root: Utf8PathBuf,
  },
  SessionCommands {
    commands: Vec<SlashCommand>,
    id: SessionId,
  },
  SessionConfigured {
    id: SessionId,
    options: Vec<ConfigOption>,
  },
  SessionEnded {
    id: SessionId,
  },
  SessionJobs {
    id: SessionId,
    jobs: Vec<Job>,
  },
  SessionStarted {
    capabilities: Capabilities,
    harness: HarnessName,
    id: SessionId,
    native: Option<String>,
    since: Option<RunId>,
    thread: ThreadId,
  },
  SettingChanged {
    key: SettingKey,
    scope: Scope,
    value: Option<SettingValue>,
  },
  SideChatStarted {
    id: ThreadId,
  },
  StepsSummarized {
    first: usize,
    run: RunId,
    summary: String,
  },
  TaskAcknowledged {
    id: TaskId,
  },
  TaskCreated {
    child: ThreadId,
    id: TaskId,
    parent: ThreadId,
    parent_run: Option<RunId>,
    run: RunId,
    title: String,
  },
  TaskEnded {
    id: TaskId,
    state: TaskOutcome,
    wake: Option<RunId>,
  },
  ThreadArchived {
    id: ThreadId,
  },
  ThreadClosed {
    id: ThreadId,
  },
  ThreadConfigured {
    id: ThreadId,
    option: String,
    value: String,
  },
  ThreadCreated {
    id: ThreadId,
    parent: Option<ThreadId>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pending: bool,
    project: ProjectId,
    title: String,
    worktree: Utf8PathBuf,
  },
  ThreadDeleted {
    id: ThreadId,
  },
  ThreadForked {
    id: ThreadId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    maker: Option<ThreadId>,
    run: RunId,
  },
  ThreadPinned {
    id: ThreadId,
  },
  ThreadRenamed {
    id: ThreadId,
    title: String,
  },
  ThreadReopened {
    id: ThreadId,
  },
  ThreadRewound {
    run: RunId,
    thread: ThreadId,
  },
  ThreadSnoozed {
    id: ThreadId,
    until: Timestamp,
  },
  ThreadTitled {
    id: ThreadId,
    title: String,
  },
  ThreadUnarchived {
    id: ThreadId,
  },
  ThreadUnpinned {
    id: ThreadId,
  },
  ThreadUnread {
    id: ThreadId,
  },
  ThreadViewed {
    run: RunId,
    thread: ThreadId,
  },
  ThreadWoke {
    id: ThreadId,
  },
  UpstreamChanged {
    thread: ThreadId,
    upstream: Option<Upstream>,
  },
  UsageRecorded {
    at: Timestamp,
    run: RunId,
    usage: Usage,
  },
  WorktreeAdded {
    #[serialize_always]
    base: Option<String>,
    branch: Option<String>,
    remote: Option<String>,
    thread: ThreadId,
  },
  WorktreeBranched {
    branch: Option<String>,
    remote: Option<String>,
    thread: ThreadId,
  },
  WorktreeCancelled {
    thread: ThreadId,
  },
  WorktreeChanged {
    files: Vec<FileChange>,
    thread: ThreadId,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    uncommitted: bool,
  },
  WorktreeCleaned {
    cleanup: CleanupId,
    entry: CleanupEntry,
  },
  WorktreeCommitFailed {
    commit: Option<String>,
    message: String,
    thread: ThreadId,
  },
  WorktreeCommitPhase {
    phase: CommitPhase,
    thread: ThreadId,
  },
  WorktreeCommitted {
    commit: String,
    pushed: bool,
    thread: ThreadId,
  },
  WorktreeCommitting {
    message: Option<String>,
    #[serde(flatten)]
    publish: Publish,
    thread: ThreadId,
  },
  WorktreeFailed {
    message: String,
    thread: ThreadId,
  },
  WorktreePlanned {
    commands: Vec<String>,
    thread: ThreadId,
  },
  WorktreeProgressed {
    stage: WorktreeStage,
    thread: ThreadId,
  },
  WorktreeRequested {
    #[serde(flatten)]
    request: WorktreeRequest,
    thread: ThreadId,
  },
  WorktreeRetried {
    thread: ThreadId,
  },
  WorktreeSetup {
    command: String,
    thread: ThreadId,
  },
  WorktreeSynced {
    commit: String,
    pushed: bool,
    thread: ThreadId,
  },
  WorktreeSyncing {
    sync: SyncKind,
    thread: ThreadId,
  },
}

impl Event {
  #[must_use]
  pub fn ends_run(&self) -> Option<RunId> {
    match self {
      Self::RunCancelled { id }
      | Self::RunCompleted { id, .. }
      | Self::RunFailed { id, .. }
      | Self::RunLimited { id, .. } => Some(*id),
      _ => None,
    }
  }
}
