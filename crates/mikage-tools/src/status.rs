use super::*;

#[derive(Clone, Copy, Debug, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Status {
  Closed,
  Failed,
  Idle,
  Working,
}

impl Status {
  pub(crate) fn of(state: &State, thread: ThreadId) -> Self {
    if state
      .threads()
      .get(&thread)
      .is_none_or(|thread| thread.state == ThreadState::Closed)
    {
      return Self::Closed;
    }

    let runs = state
      .runs()
      .values()
      .filter(|run| run.thread == thread)
      .collect::<Vec<&Run>>();

    if runs
      .iter()
      .any(|run| matches!(run.state, RunState::Queued | RunState::Running))
    {
      return Self::Working;
    }

    if runs
      .last()
      .is_some_and(|run| matches!(run.state, RunState::Failed { .. }))
    {
      return Self::Failed;
    }

    Self::Idle
  }
}
