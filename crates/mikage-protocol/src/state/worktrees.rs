use super::*;

impl State {
  fn committed(&mut self, worktree: &Utf8Path) {
    for thread in self
      .threads
      .values_mut()
      .filter(|thread| thread.worktree == *worktree)
    {
      thread.uncommitted = false;
    }
  }

  pub(super) fn pull_request_opened(
    &mut self,
    pull_request: &PullRequest,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    self.thread(thread)?.pull_request = Some(pull_request.clone());

    Ok(())
  }

  pub(super) fn worktree_added(
    &mut self,
    base: Option<&str>,
    branch: Option<&str>,
    remote: Option<&str>,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    let thread = self.adding_worktree(thread)?;
    thread.base = base.map(Into::into);
    thread.branch = branch.map(Into::into);
    thread.remote = remote.map(Into::into);
    thread.worktree_state = WorktreeState::Ready;

    Ok(())
  }

  pub(super) fn worktree_changed(
    &mut self,
    files: &[FileChange],
    thread: ThreadId,
    uncommitted: bool,
  ) -> Result<(), StateError> {
    let thread = self.open_thread(thread)?;
    files.clone_into(&mut thread.changes);
    thread.uncommitted = uncommitted;

    Ok(())
  }

  pub(super) fn worktree_commit_failed(
    &mut self,
    commit: Option<&str>,
    message: &str,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    let thread = self.committing(thread)?;

    thread.commit = Some(CommitState::Failed {
      message: message.into(),
    });

    if commit.is_some() {
      let worktree = thread.worktree.clone();
      self.committed(&worktree);
    }

    Ok(())
  }

  pub(super) fn worktree_commit_phase(
    &mut self,
    phase: CommitPhase,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    if let Some(CommitState::Committing { phase: current, .. }) =
      &mut self.committing(thread)?.commit
    {
      *current = phase;
    }

    Ok(())
  }

  pub(super) fn worktree_committed(
    &mut self,
    commit: &str,
    pushed: bool,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    let thread = self.committing(thread)?;

    thread.commit = Some(CommitState::Committed {
      commit: commit.into(),
      pushed,
    });

    let worktree = thread.worktree.clone();

    self.committed(&worktree);

    Ok(())
  }

  pub(super) fn worktree_committing(
    &mut self,
    pr: bool,
    push: bool,
    id: ThreadId,
  ) -> Result<(), StateError> {
    let thread = self.open_thread(id)?;

    ensure! {
      thread.worktree_state == WorktreeState::Ready,
      state_error::WorktreeNotReady { id },
    }

    ensure! {
      !matches!(thread.commit, Some(CommitState::Committing { .. })),
      state_error::CommitPending { id },
    }

    thread.commit = Some(CommitState::Committing {
      phase: CommitPhase::Committing,
      pr,
      push,
    });

    Ok(())
  }

  pub(super) fn worktree_failed(
    &mut self,
    message: &str,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    self.adding_worktree(thread)?.worktree_state = WorktreeState::Failed {
      message: message.into(),
    };

    Ok(())
  }

  pub(super) fn worktree_setup(
    &mut self,
    command: &str,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    self.adding_worktree(thread)?.worktree_state = WorktreeState::Setup {
      command: command.into(),
    };

    Ok(())
  }
}
