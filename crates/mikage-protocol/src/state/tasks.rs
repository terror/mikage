use super::*;

impl State {
  pub(super) fn task_acknowledged(
    &mut self,
    id: TaskId,
  ) -> Result<(), StateError> {
    self.task(id)?.acknowledged = true;

    Ok(())
  }

  pub(super) fn task_created(
    &mut self,
    child: ThreadId,
    id: TaskId,
    parent: ThreadId,
    parent_run: Option<RunId>,
    run: RunId,
    title: &str,
  ) -> Result<(), StateError> {
    ensure! {
      !self.tasks.contains_key(&id),
      state_error::TaskExists { id },
    }

    self.open_thread(parent)?;

    self.open_thread(child)?;

    self.thread_run(child, run)?;

    self.tasks.insert(
      id,
      Task {
        acknowledged: false,
        child,
        parent,
        parent_run,
        run,
        state: TaskState::Running,
        title: title.into(),
        wake: None,
      },
    );

    Ok(())
  }

  pub(super) fn task_ended(
    &mut self,
    id: TaskId,
    state: &TaskState,
    wake: Option<RunId>,
  ) -> Result<(), StateError> {
    ensure! {
      *state != TaskState::Running,
      state_error::TaskRunning { id },
    }

    let task = self.task(id)?;

    ensure! {
      task.state == TaskState::Running,
      state_error::TaskFinished { id },
    }

    task.state = state.clone();

    task.wake = wake;

    Ok(())
  }
}
