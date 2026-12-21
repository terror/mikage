use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum Response {
  AutomationCreated {
    automation: AutomationId,
  },
  AutomationOpened {
    thread: ThreadId,
  },
  AutomationTriggered {
    run: RunId,
    thread: ThreadId,
  },
  Branches {
    branches: Vec<String>,
    current: Option<String>,
  },
  CleanupStarted {
    cleanup: CleanupId,
  },
  Delegated {
    run: RunId,
    task: TaskId,
    thread: ThreadId,
  },
  Diff {
    files: Vec<FileDiff>,
  },
  Done,
  Files {
    files: Vec<String>,
  },
  Harnesses {
    harnesses: Vec<HarnessInfo>,
  },
  ProjectOpened {
    project: ProjectId,
  },
  RunQueued {
    run: RunId,
  },
  RunStarted {
    run: RunId,
  },
  SessionStarted {
    session: SessionId,
  },
  ThreadCreated {
    thread: ThreadId,
  },
}
