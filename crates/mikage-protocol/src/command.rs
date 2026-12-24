use super::*;

#[skip_serializing_none]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum Command {
  ArchiveThread {
    archived: bool,
    thread: ThreadId,
  },
  Branches {
    project: ProjectId,
    thread: Option<ThreadId>,
  },
  Cancel {
    run: RunId,
  },
  CancelClone {
    clone: CloneId,
  },
  CancelWorktree {
    thread: ThreadId,
  },
  Cleanup,
  CloneProject {
    root: Utf8PathBuf,
    url: CloneUrl,
  },
  CloseThread {
    thread: ThreadId,
  },
  Commit {
    branch: Option<BranchName>,
    files: Option<Vec<String>>,
    message: Option<String>,
    #[serde(flatten)]
    publish: Publish,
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
    thread: Option<ThreadId>,
  },
  CreateBranch {
    branch: BranchName,
    thread: ThreadId,
  },
  CreateProject {
    root: Utf8PathBuf,
  },
  CreateThread {
    placement: Placement,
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
  EditRun {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    attachments: Vec<Attachment>,
    run: RunId,
    text: PromptText,
  },
  EndSession {
    session: SessionId,
  },
  Files {
    project: ProjectId,
    thread: Option<ThreadId>,
  },
  ForkThread {
    maker: Option<ThreadId>,
    run: Option<RunId>,
    thread: ThreadId,
  },
  Harnesses,
  Machine,
  MarkUnread {
    thread: ThreadId,
  },
  Message {
    from: ThreadId,
    interrupt: bool,
    text: String,
    thread: ThreadId,
  },
  MoveRun {
    before: Option<RunId>,
    run: RunId,
  },
  OpenAutomation {
    automation: AutomationId,
  },
  OpenProject {
    root: Utf8PathBuf,
  },
  OpenScratch,
  PauseAutomation {
    automation: AutomationId,
    paused: bool,
  },
  PinThread {
    pinned: bool,
    thread: ThreadId,
  },
  Probe {
    harness: Option<HarnessName>,
  },
  Pull {
    thread: ThreadId,
  },
  Push {
    branch: Option<BranchName>,
    thread: ThreadId,
  },
  ReadFile {
    path: String,
    thread: ThreadId,
  },
  Refresh {
    thread: ThreadId,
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
  ResumeLimited {
    thread: ThreadId,
    when: ResumeWhen,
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
    harness: Option<HarnessName>,
    mode: SendMode,
    text: PromptText,
    thread: ThreadId,
  },
  SignIn {
    harness: HarnessName,
    method: String,
  },
  SnoozeThread {
    thread: ThreadId,
    until: Option<Timestamp>,
  },
  StartSideChat {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    attachments: Vec<Attachment>,
    text: PromptText,
    thread: ThreadId,
  },
  SteerRun {
    run: RunId,
  },
  Stop {
    run: RunId,
  },
  SwitchBranch {
    branch: BranchName,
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
}

impl Command {
  #[must_use]
  pub fn answer(&self) -> ResponseKind {
    match self {
      Self::ArchiveThread { .. }
      | Self::Cancel { .. }
      | Self::CancelClone { .. }
      | Self::CancelWorktree { .. }
      | Self::CloseThread { .. }
      | Self::Commit { .. }
      | Self::Configure { .. }
      | Self::ConfigureSettings { .. }
      | Self::CreateBranch { .. }
      | Self::DeleteAutomation { .. }
      | Self::DeleteThread { .. }
      | Self::EditRun { .. }
      | Self::EndSession { .. }
      | Self::MarkUnread { .. }
      | Self::MoveRun { .. }
      | Self::PauseAutomation { .. }
      | Self::PinThread { .. }
      | Self::Probe { .. }
      | Self::Pull { .. }
      | Self::Push { .. }
      | Self::Refresh { .. }
      | Self::RemoveProject { .. }
      | Self::RenameThread { .. }
      | Self::ReopenThread { .. }
      | Self::Resolve { .. }
      | Self::Resume { .. }
      | Self::ResumeLimited { .. }
      | Self::Rewind { .. }
      | Self::SignIn { .. }
      | Self::SnoozeThread { .. }
      | Self::SteerRun { .. }
      | Self::Stop { .. }
      | Self::SwitchBranch { .. }
      | Self::UpdateAutomation { .. }
      | Self::ViewThread { .. } => ResponseKind::Done,
      Self::Branches { .. } => ResponseKind::Branches,
      Self::Cleanup => ResponseKind::CleanupStarted,
      Self::CloneProject { .. } => ResponseKind::CloneStarted,
      Self::CreateAutomation { .. } => ResponseKind::AutomationCreated,
      Self::CreateProject { .. }
      | Self::OpenProject { .. }
      | Self::OpenScratch => ResponseKind::ProjectOpened,
      Self::CreateThread { .. }
      | Self::ForkThread { .. }
      | Self::StartSideChat { .. } => ResponseKind::ThreadCreated,
      Self::Delegate { .. } => ResponseKind::Delegated,
      Self::Diff { .. } => ResponseKind::Diff,
      Self::Files { .. } => ResponseKind::Files,
      Self::Harnesses => ResponseKind::Harnesses,
      Self::Machine => ResponseKind::Machine,
      Self::Message { .. } | Self::Send { .. } => ResponseKind::RunQueued,
      Self::OpenAutomation { .. } => ResponseKind::AutomationOpened,
      Self::ReadFile { .. } => ResponseKind::File,
      Self::RunAutomation { .. } => ResponseKind::AutomationTriggered,
    }
  }
}
