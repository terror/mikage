use super::*;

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    next: Option<Timestamp>,
    spec: AutomationSpec,
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    next: Option<Timestamp>,
  },
  AutomationSkipped {
    id: AutomationId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    next: Option<Timestamp>,
    reason: String,
  },
  AutomationThreaded {
    id: AutomationId,
    thread: ThreadId,
  },
  AutomationTriggered {
    id: AutomationId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    next: Option<Timestamp>,
    run: RunId,
    thread: ThreadId,
  },
  AutomationUpdated {
    id: AutomationId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    next: Option<Timestamp>,
    spec: AutomationSpec,
  },
  CleanupStarted {
    entries: Vec<CleanupEntry>,
    id: CleanupId,
    threads: Vec<ThreadId>,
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
  RunFailed {
    id: RunId,
    message: String,
    #[serde(default, skip_serializing_if = "Transcript::is_empty")]
    transcript: Transcript,
  },
  RunQueued {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    attachments: Vec<Attachment>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    native: Option<String>,
    thread: ThreadId,
  },
  SettingChanged {
    key: SettingKey,
    scope: Scope,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    value: Option<SettingValue>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parent_run: Option<RunId>,
    run: RunId,
    title: String,
  },
  TaskEnded {
    id: TaskId,
    state: TaskOutcome,
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
  ThreadViewed {
    run: RunId,
    thread: ThreadId,
  },
  ThreadWoke {
    id: ThreadId,
  },
  UsageRecorded {
    at: Timestamp,
    run: RunId,
    usage: Usage,
  },
  WorktreeAdded {
    base: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    remote: Option<String>,
    thread: ThreadId,
  },
  WorktreeBranched {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    remote: Option<String>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message: Option<String>,
    #[serde(flatten)]
    publish: Publish,
    thread: ThreadId,
  },
  WorktreeFailed {
    message: String,
    thread: ThreadId,
  },
  WorktreeSetup {
    command: String,
    thread: ThreadId,
  },
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn serialization() {
    assert_eq!(
      serde_json::to_string(&Event::ThreadCreated {
        id: "00000000-0000-0000-0000-000000000000".parse().unwrap(),
        parent: None,
        pending: false,
        project: "00000000-0000-0000-0000-000000000000".parse().unwrap(),
        title: "bar".into(),
        worktree: "/baz".into(),
      })
      .unwrap(),
      r#"{"type":"thread-created","id":"00000000-0000-0000-0000-000000000000","project":"00000000-0000-0000-0000-000000000000","title":"bar","worktree":"/baz"}"#,
    );
  }
}
