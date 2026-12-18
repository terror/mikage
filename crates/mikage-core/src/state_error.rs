use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum StateError {
  #[snafu(display("session `{id}` already ended"))]
  SessionEnded {
    backtrace: Option<Backtrace>,
    id: SessionId,
  },
  #[snafu(display("session `{id}` already exists"))]
  SessionExists {
    backtrace: Option<Backtrace>,
    id: SessionId,
  },
  #[snafu(display("session `{id}` not found"))]
  SessionNotFound {
    backtrace: Option<Backtrace>,
    id: SessionId,
  },
  #[snafu(display("task `{id}` is closed"))]
  TaskClosed {
    backtrace: Option<Backtrace>,
    id: TaskId,
  },
  #[snafu(display("task `{id}` already exists"))]
  TaskExists {
    backtrace: Option<Backtrace>,
    id: TaskId,
  },
  #[snafu(display("task `{id}` not found"))]
  TaskNotFound {
    backtrace: Option<Backtrace>,
    id: TaskId,
  },
}
