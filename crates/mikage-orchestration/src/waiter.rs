use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Waiter {
  pub(crate) task: TaskId,
  turn: Option<RunId>,
}

impl Waiter {
  pub(crate) fn new(state: &State, id: TaskId) -> Result<Self> {
    let task = state.task(id)?;

    Ok(Self {
      task: id,
      turn: state.running(task.parent).map(|(run, _)| run),
    })
  }

  pub(crate) fn present(self, state: &State) -> bool {
    self.turn.is_none_or(|turn| {
      state
        .runs()
        .get(&turn)
        .is_some_and(|run| run.state == RunState::Running)
    })
  }
}
