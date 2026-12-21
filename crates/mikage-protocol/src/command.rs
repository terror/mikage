use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum Command {
  ArchiveThread {
    thread: ThreadId,
  },
  Branches {
    project: ProjectId,
  },
  Cancel {
    run: RunId,
  },
  Cleanup,
  CloseThread {
    thread: ThreadId,
  },
  Commit {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message: Option<String>,
    push: bool,
    thread: ThreadId,
  },
  Configure {
    option: String,
    thread: ThreadId,
    value: String,
  },
  ConfigureSettings {
    changes: Vec<Change>,
  },
  CreateAutomation {
    spec: AutomationSpec,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    thread: Option<ThreadId>,
  },
  CreateThread {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    base: Option<String>,
    project: ProjectId,
    title: String,
  },
  Delegate {
    harness: HarnessName,
    parent: ThreadId,
    prompt: String,
    title: String,
    workspace: Workspace,
  },
  DeleteAutomation {
    automation: AutomationId,
  },
  DeleteThread {
    thread: ThreadId,
  },
  Diff {
    options: DiffOptions,
    thread: ThreadId,
  },
  EndSession {
    session: SessionId,
  },
  Files {
    project: ProjectId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    thread: Option<ThreadId>,
  },
  ForkThread {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    run: Option<RunId>,
    thread: ThreadId,
  },
  Harnesses,
  Message {
    from: ThreadId,
    interrupt: bool,
    text: String,
    thread: ThreadId,
  },
  OpenAutomation {
    automation: AutomationId,
  },
  OpenProject {
    root: Utf8PathBuf,
  },
  OpenPullRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message: Option<String>,
    thread: ThreadId,
  },
  OpenScratch,
  PauseAutomation {
    automation: AutomationId,
  },
  PinThread {
    thread: ThreadId,
  },
  Probe {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    harness: Option<HarnessName>,
  },
  Prompt {
    session: SessionId,
    text: String,
  },
  RemoveProject {
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    force: bool,
    project: ProjectId,
  },
  RenameThread {
    thread: ThreadId,
    title: String,
  },
  ReopenThread {
    thread: ThreadId,
  },
  Resolve {
    approval: ApprovalId,
    response: ApprovalResponse,
  },
  Resume {
    thread: ThreadId,
  },
  ResumeAutomation {
    automation: AutomationId,
  },
  Rewind {
    files: bool,
    run: RunId,
  },
  RunAutomation {
    automation: AutomationId,
  },
  Send {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    attachments: Vec<Attachment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    harness: Option<HarnessName>,
    interrupt: bool,
    text: PromptText,
    thread: ThreadId,
  },
  SignIn {
    harness: HarnessName,
    method: String,
  },
  SnoozeThread {
    thread: ThreadId,
    until: Timestamp,
  },
  StartSession {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    harness: Option<HarnessName>,
    thread: ThreadId,
  },
  Stop {
    run: RunId,
  },
  UnarchiveThread {
    thread: ThreadId,
  },
  UnpinThread {
    thread: ThreadId,
  },
  UpdateAutomation {
    automation: AutomationId,
    spec: AutomationSpec,
  },
  ViewThread {
    run: RunId,
    thread: ThreadId,
  },
  WakeThread {
    thread: ThreadId,
  },
}
