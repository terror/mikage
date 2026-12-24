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

macro_rules! payloads {
  ($($pattern:pat => $payload:ty { $value:expr })*) => {
    $(
      impl TryFrom<Response> for $payload {
        type Error = Response;

        fn try_from(response: Response) -> Result<Self, Response> {
          match response {
            $pattern => Ok($value),
            response => Err(response),
          }
        }
      }
    )*
  };
}

payloads! {
  Response::AutomationCreated { automation } => AutomationId { automation }
  Response::AutomationTriggered { run, thread } => (ThreadId, RunId) { (thread, run) }
  Response::CleanupStarted { cleanup } => CleanupId { cleanup }
  Response::Delegated { run, task, thread } => (RunId, TaskId, ThreadId) { (run, task, thread) }
  Response::Done => () { () }
  Response::Harnesses { harnesses } => Vec<HarnessInfo> { harnesses }
  Response::ProjectOpened { project } => ProjectId { project }
  Response::RunQueued { run } => RunId { run }
  Response::ThreadCreated { thread } => ThreadId { thread }
}
