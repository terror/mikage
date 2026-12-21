use super::*;

impl State {
  pub(super) fn queue_paused(
    &mut self,
    id: ThreadId,
  ) -> Result<(), StateError> {
    let thread = self.open_thread(id)?;

    ensure! {
      !thread.paused,
      state_error::QueuePaused { id },
    }

    thread.paused = true;

    Ok(())
  }

  pub(super) fn queue_resumed(
    &mut self,
    id: ThreadId,
  ) -> Result<(), StateError> {
    let thread = self.open_thread(id)?;

    ensure! {
      thread.paused,
      state_error::QueueNotPaused { id },
    }

    thread.paused = false;

    Ok(())
  }

  pub(super) fn thread_archived(
    &mut self,
    id: ThreadId,
  ) -> Result<(), StateError> {
    self.idle_thread(id)?;

    let thread = self.thread(id)?;

    ensure! {
      !thread.archived,
      state_error::ThreadArchived { id },
    }

    thread.archived = true;

    Ok(())
  }

  pub(super) fn thread_closed(
    &mut self,
    id: ThreadId,
  ) -> Result<(), StateError> {
    ensure! {
      !self.sessions.values().any(|session| {
        session.thread == id && session.state == SessionState::Running
      }),
      state_error::ThreadSessionsRunning { id },
    }

    let thread = self.open_thread(id)?;

    thread.pinned = false;

    thread.snoozed = None;

    thread.state = ThreadState::Closed;

    Ok(())
  }

  pub(super) fn thread_configured(
    &mut self,
    id: ThreadId,
    option: &str,
    value: &str,
  ) -> Result<(), StateError> {
    self
      .open_thread(id)?
      .config
      .insert(option.into(), value.into());

    Ok(())
  }

  pub(super) fn thread_created(
    &mut self,
    id: ThreadId,
    parent: Option<ThreadId>,
    pending: bool,
    project: ProjectId,
    title: &str,
    worktree: &Utf8Path,
  ) -> Result<(), StateError> {
    ensure! {
      !self.threads.contains_key(&id),
      state_error::ThreadExists { id },
    }

    ensure! {
      self.projects.contains_key(&project),
      state_error::ProjectNotFound { id: project },
    }

    if let Some(parent) = parent {
      self.open_thread(parent)?;
    }

    self.threads.insert(
      id,
      Thread {
        archived: false,
        base: None,
        branch: None,
        changes: Vec::new(),
        commit: None,
        config: BTreeMap::new(),
        fork: None,
        harness: None,
        parent,
        paused: false,
        pinned: false,
        project,
        pull_request: None,
        remote: None,
        renamed: false,
        snoozed: None,
        state: ThreadState::Open,
        title: title.into(),
        uncommitted: false,
        viewed: None,
        worktree: worktree.into(),
        worktree_state: if pending {
          WorktreeState::Adding
        } else {
          WorktreeState::Ready
        },
      },
    );

    Ok(())
  }

  pub(super) fn thread_deleted(
    &mut self,
    id: ThreadId,
  ) -> Result<(), StateError> {
    ensure! {
      !self.sessions.values().any(|session| {
        session.thread == id && session.state == SessionState::Running
      }),
      state_error::ThreadSessionsRunning { id },
    }

    self.idle_thread(id)?;

    self.threads.remove(&id);

    self.runs.retain(|_, run| run.thread != id);

    self.sessions.retain(|_, session| session.thread != id);

    let sessions = &self.sessions;

    self
      .approvals
      .retain(|_, approval| sessions.contains_key(&approval.session));

    self
      .tasks
      .retain(|_, task| task.parent != id && task.child != id);

    let runs = &self.runs;

    for thread in self.threads.values_mut() {
      if thread.parent == Some(id) {
        thread.parent = None;
      }

      if thread.fork.as_ref().is_some_and(|fork| fork.thread == id) {
        thread.fork = None;
      }

      if let Some(fork) = &mut thread.fork {
        fork.runs.retain(|run| runs.contains_key(run));
      }
    }

    let runs = &self.runs;

    for automation in self.automations.values_mut() {
      automation.runs.retain(|run| runs.contains_key(run));

      if automation.thread == Some(id) {
        automation.thread = None;
      }
    }

    Ok(())
  }

  pub(super) fn thread_forked(
    &mut self,
    id: ThreadId,
    run: RunId,
  ) -> Result<(), StateError> {
    let target = self.run(run)?;

    ensure! {
      !target.state.is_active(),
      state_error::RunActive { id: run },
    }

    ensure! {
      !target.rewound,
      state_error::RunRewound { id: run },
    }

    let source = target.thread;

    ensure! {
      self.open_thread(id)?.fork.is_none()
        && !self.runs.values().any(|run| run.thread == id),
      state_error::ThreadNotEmpty { id },
    }

    let mut runs = self
      .conversation(source)
      .into_iter()
      .map(|(id, _)| id)
      .collect::<Vec<RunId>>();

    runs.truncate(runs.iter().position(|id| *id == run).unwrap() + 1);

    let Thread {
      config, harness, ..
    } = self.threads[&source].clone();

    let thread = self.thread(id)?;

    thread.config = config;

    thread.fork = Some(Fork {
      runs,
      thread: source,
    });

    thread.harness = harness;

    Ok(())
  }

  pub(super) fn thread_pinned(
    &mut self,
    id: ThreadId,
  ) -> Result<(), StateError> {
    let thread = self.open_thread(id)?;

    ensure! {
      !thread.pinned,
      state_error::ThreadPinned { id },
    }

    thread.pinned = true;

    Ok(())
  }

  pub(super) fn thread_renamed(
    &mut self,
    id: ThreadId,
    title: &str,
  ) -> Result<(), StateError> {
    ensure! {
      !title.trim().is_empty(),
      state_error::ThreadTitleEmpty { id },
    }

    let thread = self.thread(id)?;

    thread.renamed = true;

    thread.title = title.into();

    Ok(())
  }

  pub(super) fn thread_reopened(
    &mut self,
    id: ThreadId,
  ) -> Result<(), StateError> {
    let thread = self.thread(id)?;

    ensure! {
      thread.state == ThreadState::Closed,
      state_error::ThreadOpen { id },
    }

    thread.state = ThreadState::Open;

    thread.worktree_state = WorktreeState::Adding;

    Ok(())
  }

  pub(super) fn thread_rewound(
    &mut self,
    run: RunId,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    self.open_thread(thread)?;

    ensure! {
      !self.thread_run(thread, run)?.rewound,
      state_error::RunRewound { id: run },
    }

    ensure! {
      !self
        .runs
        .values()
        .any(|candidate| candidate.thread == thread && candidate.state.is_active()),
      state_error::ThreadRunning { id: thread },
    }

    for (_, candidate) in self.runs.range_mut(run..) {
      if candidate.thread == thread {
        candidate.rewound = true;
      }
    }

    for session in self.sessions.values_mut() {
      if session.thread == thread {
        session.native = None;
      }
    }

    Ok(())
  }

  pub(super) fn thread_snoozed(
    &mut self,
    id: ThreadId,
    until: Timestamp,
  ) -> Result<(), StateError> {
    self.open_thread(id)?.snoozed = Some(until);

    Ok(())
  }

  pub(super) fn thread_titled(
    &mut self,
    id: ThreadId,
    title: &str,
  ) -> Result<(), StateError> {
    ensure! {
      !title.trim().is_empty(),
      state_error::ThreadTitleEmpty { id },
    }

    let thread = self.thread(id)?;

    ensure! {
      !thread.renamed,
      state_error::ThreadRenamed { id },
    }

    thread.title = title.into();

    Ok(())
  }

  pub(super) fn thread_unarchived(
    &mut self,
    id: ThreadId,
  ) -> Result<(), StateError> {
    let thread = self.thread(id)?;

    ensure! {
      thread.archived,
      state_error::ThreadNotArchived { id },
    }

    thread.archived = false;

    Ok(())
  }

  pub(super) fn thread_unpinned(
    &mut self,
    id: ThreadId,
  ) -> Result<(), StateError> {
    let thread = self.thread(id)?;

    ensure! {
      thread.pinned,
      state_error::ThreadNotPinned { id },
    }

    thread.pinned = false;

    Ok(())
  }

  pub(super) fn thread_viewed(
    &mut self,
    run: RunId,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    self.thread_run(thread, run)?;

    let thread = self.thread(thread)?;

    thread.viewed = thread.viewed.max(Some(run));

    Ok(())
  }

  pub(super) fn thread_woke(&mut self, id: ThreadId) -> Result<(), StateError> {
    let thread = self.thread(id)?;

    ensure! {
      thread.snoozed.is_some(),
      state_error::ThreadNotSnoozed { id },
    }

    thread.snoozed = None;

    Ok(())
  }
}
