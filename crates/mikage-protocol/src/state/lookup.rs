use super::*;

impl State {
  pub(super) fn adding_worktree(
    &mut self,
    id: ThreadId,
  ) -> Result<&mut Thread, StateError> {
    let thread = self.thread(id)?;

    ensure! {
      thread.worktree_state.pending(),
      state_error::WorktreeNotAdding { id },
    }

    Ok(thread)
  }

  pub(super) fn automation(
    &mut self,
    id: AutomationId,
  ) -> Result<&mut Automation, StateError> {
    self
      .automations
      .get_mut(&id)
      .context(state_error::AutomationNotFound { id })
  }

  pub(super) fn committing(
    &mut self,
    id: ThreadId,
  ) -> Result<&mut Thread, StateError> {
    let thread = self.thread(id)?;

    ensure! {
      matches!(thread.commit, Some(CommitState::Committing { .. })),
      state_error::CommitNotPending { id },
    }

    Ok(thread)
  }

  pub(super) fn idle_session(
    &mut self,
    id: SessionId,
  ) -> Result<&mut Session, StateError> {
    ensure! {
      self.session_run(id).is_none(),
      state_error::SessionBusy { id },
    }

    self.running_session(id)
  }

  pub(super) fn idle_thread(&self, id: ThreadId) -> Result<(), StateError> {
    ensure! {
      self.threads.contains_key(&id),
      state_error::ThreadNotFound { id },
    }

    ensure! {
      !self
        .runs
        .values()
        .any(|run| run.thread == id && run.state.is_active()),
      state_error::ThreadRunning { id },
    }

    Ok(())
  }

  pub(super) fn open_thread(
    &mut self,
    id: ThreadId,
  ) -> Result<&mut Thread, StateError> {
    let thread = self.thread(id)?;

    ensure! {
      thread.state == ThreadState::Open,
      state_error::ThreadClosed { id },
    }

    Ok(thread)
  }

  pub(super) fn pending_approval(
    &mut self,
    id: ApprovalId,
  ) -> Result<&mut Approval, StateError> {
    let approval = self
      .approvals
      .get_mut(&id)
      .context(state_error::ApprovalNotFound { id })?;

    match approval.state {
      ApprovalState::Expired { .. } => {
        state_error::ApprovalExpired { id }.fail()
      }
      ApprovalState::Pending => Ok(approval),
      ApprovalState::Resolved { .. } => {
        state_error::ApprovalResolved { id }.fail()
      }
    }
  }

  pub(super) fn queued_run(
    &mut self,
    id: RunId,
  ) -> Result<&mut Run, StateError> {
    let run = self.run(id)?;

    ensure! {
      run.state == RunState::Queued,
      state_error::RunNotQueued { id },
    }

    Ok(run)
  }

  pub(super) fn run(&mut self, id: RunId) -> Result<&mut Run, StateError> {
    self
      .runs
      .get_mut(&id)
      .context(state_error::RunNotFound { id })
  }

  pub(super) fn running_run(
    &mut self,
    id: RunId,
  ) -> Result<&mut Run, StateError> {
    let run = self.run(id)?;

    ensure! {
      run.state == RunState::Running,
      state_error::RunFinished { id },
    }

    Ok(run)
  }

  pub(super) fn running_session(
    &mut self,
    id: SessionId,
  ) -> Result<&mut Session, StateError> {
    let session = self
      .sessions
      .get_mut(&id)
      .context(state_error::SessionNotFound { id })?;

    ensure! {
      session.state == SessionState::Running,
      state_error::SessionEnded { id },
    }

    Ok(session)
  }

  pub(super) fn session_run(
    &self,
    session: SessionId,
  ) -> Option<(RunId, &Run)> {
    self
      .runs
      .iter()
      .find(|(_, run)| {
        run.session == Some(session) && run.state == RunState::Running
      })
      .map(|(id, run)| (*id, run))
  }

  pub(super) fn task(&mut self, id: TaskId) -> Result<&mut Task, StateError> {
    self
      .tasks
      .get_mut(&id)
      .context(state_error::TaskNotFound { id })
  }

  pub(super) fn thread(
    &mut self,
    id: ThreadId,
  ) -> Result<&mut Thread, StateError> {
    self
      .threads
      .get_mut(&id)
      .context(state_error::ThreadNotFound { id })
  }

  pub(super) fn thread_run(
    &self,
    thread: ThreadId,
    run: RunId,
  ) -> Result<&Run, StateError> {
    self
      .runs
      .get(&run)
      .filter(|candidate| candidate.thread == thread)
      .context(state_error::RunNotFound { id: run })
  }
}
