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

    if state.active(thread) {
      return Self::Working;
    }

    if state
      .runs_of(thread)
      .next_back()
      .is_some_and(|(_, run)| matches!(run.state, RunState::Failed { .. }))
    {
      return Self::Failed;
    }

    Self::Idle
  }
}
