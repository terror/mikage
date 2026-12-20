use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Request {
  Archive {
    archived: bool,
    thread: ThreadId,
  },
  Automate {
    action: AutomationAction,
    automation: AutomationId,
  },
  Branches(ProjectId),
  Cancel(RunId),
  Close {
    sessions: Vec<SessionId>,
    thread: ThreadId,
  },
  Commit {
    message: Option<String>,
    push: bool,
    thread: ThreadId,
  },
  Configure {
    option: String,
    thread: ThreadId,
    value: String,
  },
  Create {
    base: Option<String>,
    config: BTreeMap<String, String>,
    harness: HarnessName,
    project: ProjectId,
    prompt: Prompt,
  },
  Delete(ThreadId),
  Diff(ThreadId, DiffOptions),
  EndSession(SessionId),
  Files(ProjectId, Option<ThreadId>),
  Fork {
    run: Option<RunId>,
    thread: ThreadId,
  },
  Open(Utf8PathBuf),
  OpenAutomation(AutomationId),
  Pin {
    pinned: bool,
    thread: ThreadId,
  },
  Pr {
    message: Option<String>,
    thread: ThreadId,
  },
  Probe(Option<HarnessName>),
  Remove(ProjectId),
  Rename {
    thread: ThreadId,
    title: String,
  },
  Resolve {
    approval: ApprovalId,
    response: ApprovalResponse,
  },
  Resume(ThreadId),
  Rewind {
    files: bool,
    run: RunId,
  },
  Scratch {
    select: bool,
  },
  Send {
    harness: HarnessName,
    interrupt: bool,
    prompt: Prompt,
    thread: ThreadId,
  },
  Settings(Vec<mikage_protocol::Change>),
  SignIn {
    harness: HarnessName,
    method: String,
  },
  Snooze {
    thread: ThreadId,
    until: Option<Timestamp>,
  },
  Stop(RunId),
  View {
    run: RunId,
    thread: ThreadId,
  },
}
