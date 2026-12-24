use super::*;

#[derive(
  Clone, Debug, Deserialize, EnumDiscriminants, PartialEq, Serialize,
)]
#[serde(rename_all = "kebab-case", tag = "type")]
#[strum_discriminants(name(ResponseKind), derive(EnumIter))]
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
    default: Option<String>,
    occupied: Vec<String>,
  },
  CleanupStarted {
    cleanup: CleanupId,
  },
  CloneStarted {
    clone: CloneId,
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
  File {
    contents: FileContents,
    size: u64,
  },
  Files {
    files: Vec<String>,
  },
  Harnesses {
    harnesses: Vec<HarnessInfo>,
  },
  Machine {
    machine: Machine,
  },
  ProjectOpened {
    project: ProjectId,
  },
  RunQueued {
    run: RunId,
  },
  ThreadCreated {
    thread: ThreadId,
  },
}
