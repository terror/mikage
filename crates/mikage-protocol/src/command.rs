use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum Command {
  Branches {
    project: ProjectId,
  },
  Cancel {
    run: RunId,
  },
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
  Harnesses,
  Message {
    from: ThreadId,
    interrupt: bool,
    text: String,
    thread: ThreadId,
  },
  OpenProject {
    root: Utf8PathBuf,
  },
  OpenScratch,
  PinThread {
    thread: ThreadId,
  },
  Prompt {
    session: SessionId,
    text: String,
  },
  RenameThread {
    thread: ThreadId,
    title: String,
  },
  Resolve {
    approval: ApprovalId,
    response: ApprovalResponse,
  },
  Rewind {
    files: bool,
    run: RunId,
  },
  Send {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    attachments: Vec<Attachment>,
    harness: HarnessName,
    text: String,
    thread: ThreadId,
  },
  StartSession {
    harness: HarnessName,
    thread: ThreadId,
  },
  UnpinThread {
    thread: ThreadId,
  },
  ViewThread {
    run: RunId,
    thread: ThreadId,
  },
}
