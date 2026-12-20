use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Request {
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
  Diff(ThreadId, DiffOptions),
  EndSession(SessionId),
  Files(ProjectId, Option<ThreadId>),
  Open(Utf8PathBuf),
  Pin {
    pinned: bool,
    thread: ThreadId,
  },
  Probe(Option<HarnessName>),
  Rename {
    thread: ThreadId,
    title: String,
  },
  Reschedule {
    automation: AutomationId,
    spec: AutomationSpec,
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
  Schedule(AutomationSpec),
  Scratch,
  Send {
    harness: HarnessName,
    interrupt: bool,
    prompt: Prompt,
    thread: ThreadId,
  },
  Settings {
    project: Option<ProjectId>,
    settings: Vec<Setting>,
  },
  SignIn {
    harness: HarnessName,
    method: String,
  },
  Stop(RunId),
  View {
    run: RunId,
    thread: ThreadId,
  },
}
