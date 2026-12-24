use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub(crate) enum ToolError {
  #[snafu(display(
    "automation `{id}` runs in a thread with mode `{mode}`, above this \
    session's mode `{ceiling}`"
  ))]
  AutomationAboveSession {
    ceiling: String,
    id: AutomationId,
    mode: String,
  },
  #[snafu(display("automation `{id}` not found"))]
  AutomationNotFound { id: AutomationId },
  #[snafu(display(
    "this session's mode `{mode}` is read-only, so it cannot commit, push or \
     open a pull request: a person can change this thread's mode or do it \
     instead"
  ))]
  CommitReadOnly { mode: String },
  #[snafu(transparent)]
  Cron { source: CronError },
  #[snafu(display("minutes must be at least 1"))]
  IntervalZero,
  #[snafu(display("mode `{mode}` is above this session's mode `{ceiling}`"))]
  ModeAboveSession { ceiling: String, mode: String },
  #[snafu(transparent)]
  Orchestrator { source: mikage_orchestration::Error },
  #[snafu(display("only a person can do that"))]
  PersonOnly,
  #[snafu(display(
    "removing a project needs full access, which this session does not have: \
     a person can give this thread full access or remove the project"
  ))]
  ProjectAccess,
  #[snafu(display("project path `{path}` must be absolute"))]
  ProjectRelative { path: String },
  #[snafu(display("setting `{key}` needs a person's approval"))]
  SettingApproval { key: SettingKey },
  #[snafu(display("setting `{key}` must be {kind}, not `{value}`"))]
  SettingInvalid {
    key: SettingKey,
    kind: Kind,
    value: String,
  },
  #[snafu(transparent)]
  SettingKey { source: SettingKeyError },
  #[snafu(display("setting `{key}` can be changed only by a person"))]
  SettingOwner { key: SettingKey },
  #[snafu(display("task `{task}` was not started from this thread"))]
  TaskNotOwned { task: TaskId },
  #[snafu(display(
    "thread `{id}` has mode `{mode}`, above this session's mode `{ceiling}`"
  ))]
  ThreadAboveSession {
    ceiling: String,
    id: ThreadId,
    mode: String,
  },
  #[snafu(display(
    "thread `{thread}` was not started from this thread, so changing or \
     forking it needs full access: a person can give this thread full access \
     or do it instead"
  ))]
  ThreadAccess { thread: ThreadId },
  #[snafu(display(
    "{count} automations run in this thread: pass automation_id"
  ))]
  ThreadAutomations { count: usize },
  #[snafu(display("no thread or task `{id}`"))]
  ThreadNotFound { id: String },
  #[snafu(display(
    "thread `{thread}` is not a thread started from this thread or \
     its parent"
  ))]
  ThreadNotRelated { thread: ThreadId },
  #[snafu(transparent)]
  Timestamp { source: TimestampError },
  #[snafu(display("unexpected response: {response:?}"))]
  UnexpectedResponse { response: Response },
}
