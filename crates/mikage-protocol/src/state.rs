use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
  approvals: BTreeMap<ApprovalId, Approval>,
  automations: BTreeMap<AutomationId, Automation>,
  harnesses: BTreeMap<HarnessName, Probe>,
  projects: BTreeMap<ProjectId, Project>,
  runs: BTreeMap<RunId, Run>,
  sessions: BTreeMap<SessionId, Session>,
  settings: Settings,
  tasks: BTreeMap<TaskId, Task>,
  threads: BTreeMap<ThreadId, Thread>,
}

impl State {
  fn adding_worktree(
    &mut self,
    id: ThreadId,
  ) -> Result<&mut Thread, StateError> {
    let thread = self
      .threads
      .get_mut(&id)
      .context(state_error::ThreadNotFound { id })?;

    ensure! {
      thread.worktree_state.pending(),
      state_error::WorktreeNotAdding { id },
    }

    Ok(thread)
  }

  pub fn apply(&mut self, event: &Event) -> Result<(), StateError> {
    match event {
      Event::ApprovalExpired { id, reason } => {
        self.pending_approval(*id)?.state = ApprovalState::Expired {
          reason: reason.clone(),
        };
      }
      Event::ApprovalRequested {
        detail,
        id,
        input,
        options,
        session,
        title,
      } => {
        ensure! {
          !self.approvals.contains_key(id),
          state_error::ApprovalExists { id: *id },
        }

        self.running_session(*session)?;

        let run = self.runs.iter().find(|(_, run)| {
          run.session == Some(*session) && run.state == RunState::Running
        });

        self.approvals.insert(
          *id,
          Approval {
            detail: detail.clone(),
            index: run.map_or(0, |(_, run)| run.transcript.items().len()),
            input: *input,
            options: options.clone(),
            run: run.map(|(id, _)| *id),
            session: *session,
            state: ApprovalState::Pending,
            title: title.clone(),
          },
        );
      }
      Event::ApprovalResolved { id, response } => {
        let approval = self.pending_approval(*id)?;

        match response {
          ApprovalResponse::Answered { .. } => ensure! {
            approval.input,
            state_error::ApprovalInput { id: *id },
          },
          ApprovalResponse::Declined => {}
          ApprovalResponse::Selected { option } => ensure! {
            approval.options.iter().any(|candidate| candidate.id == *option),
            state_error::ApprovalOptionNotFound { id: *id, option },
          },
        }

        approval.state = ApprovalState::Resolved {
          response: response.clone(),
        };
      }
      Event::AutomationCreated { id, next, spec } => {
        ensure! {
          !self.automations.contains_key(id),
          state_error::AutomationExists { id: *id },
        }

        self.check_automation(*id, spec)?;

        self.automations.insert(
          *id,
          Automation {
            next: *next,
            paused: false,
            runs: Vec::new(),
            skipped: None,
            spec: spec.clone(),
          },
        );
      }
      Event::AutomationDeleted { id } => {
        self
          .automations
          .remove(id)
          .context(state_error::AutomationNotFound { id: *id })?;
      }
      Event::AutomationPaused { id } => {
        let automation = self.automation(*id)?;

        ensure! {
          !automation.paused,
          state_error::AutomationPaused { id: *id },
        }

        automation.next = None;

        automation.paused = true;
      }
      Event::AutomationResumed { id, next } => {
        let automation = self.automation(*id)?;

        ensure! {
          automation.paused,
          state_error::AutomationNotPaused { id: *id },
        }

        automation.next = *next;

        automation.paused = false;
      }
      Event::AutomationSkipped { id, next, reason } => {
        let automation = self.automation(*id)?;

        automation.next = *next;

        automation.skipped = Some(reason.clone());
      }
      Event::AutomationTriggered {
        id,
        next,
        run,
        thread,
      } => {
        ensure! {
          self.runs.get(run).is_some_and(|candidate| candidate.thread == *thread),
          state_error::RunNotFound { id: *run },
        }

        let automation = self.automation(*id)?;

        automation.next = *next;

        automation.runs.push(*run);

        automation.skipped = None;
      }
      Event::AutomationUpdated { id, next, spec } => {
        self.automation(*id)?;

        self.check_automation(*id, spec)?;

        let automation = self.automation(*id)?;

        automation.next = *next;

        automation.spec = spec.clone();
      }
      Event::HarnessProbed { harness, probe } => {
        self.harnesses.insert(harness.clone(), probe.clone());
      }
      Event::ItemUpdated { index, item, run } => {
        let transcript = &mut self.running_run(*run)?.transcript;

        ensure! {
          transcript.set(*index, item.clone()),
          state_error::ItemIndex { index: *index, run: *run },
        }
      }
      Event::ProjectCreated { id, name, root } => {
        self.create_project(
          *id,
          Project {
            name: name.clone(),
            root: root.clone(),
            scratch: false,
          },
        )?;
      }
      Event::QueuePaused { thread: id } => {
        let thread = self.open_thread(*id)?;

        ensure! {
          !thread.paused,
          state_error::QueuePaused { id: *id },
        }

        thread.paused = true;
      }
      Event::QueueResumed { thread: id } => {
        let thread = self.open_thread(*id)?;

        ensure! {
          thread.paused,
          state_error::QueueNotPaused { id: *id },
        }

        thread.paused = false;
      }
      Event::RunCancelled { id } => {
        self.queued_run(*id)?.state = RunState::Cancelled;
      }
      Event::RunCheckpointed { checkpoint, id } => {
        self.queued_run(*id)?.checkpoint = Some(checkpoint.clone());
      }
      Event::RunDiffed {
        checkpoint,
        files,
        id,
      } => {
        let run = self.running_run(*id)?;

        ensure! {
          run.checkpoint.is_some(),
          state_error::RunNoCheckpoint { id: *id },
        }

        ensure! {
          run.end.is_none(),
          state_error::RunDiffed { id: *id },
        }

        run.end = Some(checkpoint.clone());

        run.changes.clone_from(files);
      }
      Event::RunCompleted {
        id,
        stop_reason,
        transcript,
      } => {
        let run = self.running_run(*id)?;

        if !transcript.is_empty() {
          run.transcript.clone_from(transcript);
        }

        run.state = RunState::Completed {
          stop_reason: *stop_reason,
        };
      }
      Event::RunFailed {
        id,
        message,
        transcript,
      } => {
        let run = self
          .runs
          .get_mut(id)
          .context(state_error::RunNotFound { id: *id })?;

        ensure! {
          matches!(run.state, RunState::Queued | RunState::Running),
          state_error::RunFinished { id: *id },
        }

        if !transcript.is_empty() {
          run.transcript.clone_from(transcript);
        }

        run.state = RunState::Failed {
          message: message.clone(),
        };
      }
      Event::RunQueued {
        attachments,
        id,
        origin,
        prompt,
        steer,
        thread,
      } => {
        ensure! {
          !self.runs.contains_key(id),
          state_error::RunExists { id: *id },
        }

        self.open_thread(*thread)?;

        self.runs.insert(
          *id,
          Run {
            attachments: attachments.clone(),
            changes: Vec::new(),
            checkpoint: None,
            end: None,
            origin: *origin,
            prompt: prompt.clone(),
            rewound: false,
            session: None,
            state: RunState::Queued,
            steer: *steer,
            thread: *thread,
            transcript: Transcript::default(),
          },
        );
      }
      Event::RunStarted {
        id,
        prompt,
        session,
      } => {
        let thread = self.idle_session(*session)?.thread;

        match self.runs.get(id) {
          Some(run) => {
            ensure! {
              run.state == RunState::Queued,
              state_error::RunExists { id: *id },
            }

            ensure! {
              run.thread == thread,
              state_error::SessionThread {
                session: *session,
                thread: run.thread,
              },
            }
          }
          None => {
            self.runs.insert(
              *id,
              Run {
                attachments: Vec::new(),
                changes: Vec::new(),
                checkpoint: None,
                end: None,
                origin: Origin::User,
                prompt: prompt.clone(),
                rewound: false,
                session: None,
                state: RunState::Queued,
                steer: false,
                thread,
                transcript: Transcript::default(),
              },
            );
          }
        }

        let run = self.runs.get_mut(id).unwrap();

        run.session = Some(*session);

        run.state = RunState::Running;
      }
      Event::ScratchCreated { id, root } => {
        if let Some(existing) = self.scratch() {
          return state_error::ScratchExists { id: existing }.fail();
        }

        self.create_project(
          *id,
          Project {
            name: Project::SCRATCH.into(),
            root: root.clone(),
            scratch: true,
          },
        )?;
      }
      Event::SessionCommands { commands, id } => {
        self.running_session(*id)?.commands.clone_from(commands);
      }
      Event::SessionConfigured { id, options } => {
        self.running_session(*id)?.options.clone_from(options);
      }
      Event::SessionEnded { id } => {
        self.idle_session(*id)?.state = SessionState::Ended;
      }
      Event::SessionStarted {
        capabilities,
        harness,
        id,
        native,
        thread,
      } => {
        ensure! {
          !self.sessions.contains_key(id),
          state_error::SessionExists { id: *id },
        }

        self
          .open_thread(*thread)?
          .harness
          .get_or_insert_with(|| harness.clone());

        self.sessions.insert(
          *id,
          Session {
            capabilities: capabilities.clone(),
            commands: Vec::new(),
            harness: harness.clone(),
            native: native.clone(),
            options: Vec::new(),
            state: SessionState::Running,
            thread: *thread,
          },
        );
      }
      Event::SettingChanged { key, scope, value } => {
        if let Scope::Project(project) = scope {
          ensure! {
            self.projects.contains_key(project),
            state_error::ProjectNotFound { id: *project },
          }
        }

        self.settings.change(*scope, key, value.as_ref())?;
      }
      Event::TaskAcknowledged { id } => {
        self
          .tasks
          .get_mut(id)
          .context(state_error::TaskNotFound { id: *id })?
          .acknowledged = true;
      }
      Event::TaskCreated {
        child,
        id,
        parent,
        parent_run,
        run,
        title,
      } => {
        ensure! {
          !self.tasks.contains_key(id),
          state_error::TaskExists { id: *id },
        }

        self.open_thread(*parent)?;

        self.open_thread(*child)?;

        ensure! {
          self.runs.get(run).is_some_and(|candidate| candidate.thread == *child),
          state_error::RunNotFound { id: *run },
        }

        self.tasks.insert(
          *id,
          Task {
            acknowledged: false,
            child: *child,
            parent: *parent,
            parent_run: *parent_run,
            run: *run,
            state: TaskState::Running,
            title: title.clone(),
            wake: None,
          },
        );
      }
      Event::TaskEnded { id, state, wake } => {
        ensure! {
          *state != TaskState::Running,
          state_error::TaskRunning { id: *id },
        }

        let task = self
          .tasks
          .get_mut(id)
          .context(state_error::TaskNotFound { id: *id })?;

        ensure! {
          task.state == TaskState::Running,
          state_error::TaskFinished { id: *id },
        }

        task.state = state.clone();

        task.wake = *wake;
      }
      Event::ThreadClosed { id } => {
        ensure! {
          !self.sessions.values().any(|session| {
            session.thread == *id && session.state == SessionState::Running
          }),
          state_error::ThreadSessionsRunning { id: *id },
        }

        let thread = self.open_thread(*id)?;

        thread.pinned = false;

        thread.state = ThreadState::Closed;
      }
      Event::ThreadConfigured { id, option, value } => {
        self
          .open_thread(*id)?
          .config
          .insert(option.clone(), value.clone());
      }
      Event::ThreadCreated {
        id,
        parent,
        pending,
        project,
        title,
        worktree,
      } => {
        ensure! {
          !self.threads.contains_key(id),
          state_error::ThreadExists { id: *id },
        }

        ensure! {
          self.projects.contains_key(project),
          state_error::ProjectNotFound { id: *project },
        }

        if let Some(parent) = parent {
          self.open_thread(*parent)?;
        }

        self.threads.insert(
          *id,
          Thread {
            base: None,
            branch: None,
            changes: Vec::new(),
            commit: None,
            config: BTreeMap::new(),
            harness: None,
            parent: *parent,
            paused: false,
            pinned: false,
            project: *project,
            remote: None,
            state: ThreadState::Open,
            title: title.clone(),
            uncommitted: false,
            viewed: None,
            worktree: worktree.clone(),
            worktree_state: if *pending {
              WorktreeState::Adding
            } else {
              WorktreeState::Ready
            },
          },
        );
      }
      Event::ThreadPinned { id } => {
        let thread = self.open_thread(*id)?;

        ensure! {
          !thread.pinned,
          state_error::ThreadPinned { id: *id },
        }

        thread.pinned = true;
      }
      Event::ThreadRenamed { id, title } => {
        ensure! {
          !title.trim().is_empty(),
          state_error::ThreadTitleEmpty { id: *id },
        }

        self.thread(*id)?.title.clone_from(title);
      }
      Event::ThreadRewound { run, thread } => {
        self.open_thread(*thread)?;

        let rewound = self
          .runs
          .get(run)
          .filter(|candidate| candidate.thread == *thread)
          .context(state_error::RunNotFound { id: *run })?
          .rewound;

        ensure! {
          !rewound,
          state_error::RunRewound { id: *run },
        }

        ensure! {
          !self.runs.values().any(|candidate| {
            candidate.thread == *thread
              && matches!(candidate.state, RunState::Queued | RunState::Running)
          }),
          state_error::ThreadRunning { id: *thread },
        }

        for (_, candidate) in self.runs.range_mut(run..) {
          if candidate.thread == *thread {
            candidate.rewound = true;
          }
        }

        for session in self.sessions.values_mut() {
          if session.thread == *thread {
            session.native = None;
          }
        }
      }
      Event::ThreadUnpinned { id } => {
        let thread = self.thread(*id)?;

        ensure! {
          thread.pinned,
          state_error::ThreadNotPinned { id: *id },
        }

        thread.pinned = false;
      }
      Event::ThreadViewed { run, thread } => {
        ensure! {
          self.runs.get(run).is_some_and(|run| run.thread == *thread),
          state_error::RunNotFound { id: *run },
        }

        let thread = self
          .threads
          .get_mut(thread)
          .context(state_error::ThreadNotFound { id: *thread })?;

        thread.viewed = thread.viewed.max(Some(*run));
      }
      Event::WorktreeAdded {
        base,
        branch,
        remote,
        thread,
      } => {
        let thread = self.adding_worktree(*thread)?;
        thread.base.clone_from(base);
        thread.branch.clone_from(branch);
        thread.remote.clone_from(remote);
        thread.worktree_state = WorktreeState::Ready;
      }
      Event::WorktreeChanged {
        files,
        thread,
        uncommitted,
      } => {
        let thread = self.open_thread(*thread)?;
        thread.changes.clone_from(files);
        thread.uncommitted = *uncommitted;
      }
      Event::WorktreeCommitFailed {
        commit,
        message,
        thread,
      } => {
        let thread = self.committing(*thread)?;

        thread.commit = Some(CommitState::Failed {
          message: message.clone(),
        });

        if commit.is_some() {
          let worktree = thread.worktree.clone();
          self.committed(&worktree);
        }
      }
      Event::WorktreeCommitted {
        commit,
        pushed,
        thread,
      } => {
        let thread = self.committing(*thread)?;

        thread.commit = Some(CommitState::Committed {
          commit: commit.clone(),
          pushed: *pushed,
        });

        let worktree = thread.worktree.clone();

        self.committed(&worktree);
      }
      Event::WorktreeCommitting { push, thread, .. } => {
        let id = *thread;

        let thread = self.open_thread(id)?;

        ensure! {
          thread.worktree_state == WorktreeState::Ready,
          state_error::WorktreeNotReady { id },
        }

        ensure! {
          !matches!(thread.commit, Some(CommitState::Committing { .. })),
          state_error::CommitPending { id },
        }

        thread.commit = Some(CommitState::Committing { push: *push });
      }
      Event::WorktreeFailed { message, thread } => {
        self.adding_worktree(*thread)?.worktree_state = WorktreeState::Failed {
          message: message.clone(),
        };
      }
      Event::WorktreeSetup { command, thread } => {
        self.adding_worktree(*thread)?.worktree_state = WorktreeState::Setup {
          command: command.clone(),
        };
      }
    }

    Ok(())
  }

  pub fn approvals(&self) -> &BTreeMap<ApprovalId, Approval> {
    &self.approvals
  }

  fn automation(
    &mut self,
    id: AutomationId,
  ) -> Result<&mut Automation, StateError> {
    self
      .automations
      .get_mut(&id)
      .context(state_error::AutomationNotFound { id })
  }

  pub fn automations(&self) -> &BTreeMap<AutomationId, Automation> {
    &self.automations
  }

  pub fn check(&self) -> Result<(), StateError> {
    for (id, approval) in self.pending_approvals() {
      ensure! {
        self.runs.values().any(|run| {
          run.session == Some(approval.session) && run.state == RunState::Running
        }),
        state_error::ApprovalOrphaned { id: *id },
      }
    }

    let mut threads = BTreeSet::new();

    for run in self.runs.values() {
      ensure! {
        run.state != RunState::Running || threads.insert(run.thread),
        state_error::ThreadBusy { id: run.thread },
      }
    }

    Ok(())
  }

  fn check_automation(
    &self,
    id: AutomationId,
    spec: &AutomationSpec,
  ) -> Result<(), StateError> {
    ensure! {
      !spec.title.trim().is_empty(),
      state_error::AutomationTitleEmpty { id },
    }

    ensure! {
      !spec.prompt.trim().is_empty(),
      state_error::AutomationPromptEmpty { id },
    }

    ensure! {
      self.projects.contains_key(&spec.project),
      state_error::ProjectNotFound { id: spec.project },
    }

    if let Destination::Thread { thread } = spec.destination {
      let candidate = self
        .threads
        .get(&thread)
        .context(state_error::ThreadNotFound { id: thread })?;

      ensure! {
        candidate.state == ThreadState::Open,
        state_error::ThreadClosed { id: thread },
      }

      ensure! {
        candidate.project == spec.project,
        state_error::ThreadProject { project: spec.project, thread },
      }
    }

    Ok(())
  }

  fn committed(&mut self, worktree: &Utf8Path) {
    for thread in self
      .threads
      .values_mut()
      .filter(|thread| thread.worktree == *worktree)
    {
      thread.uncommitted = false;
    }
  }

  fn committing(&mut self, id: ThreadId) -> Result<&mut Thread, StateError> {
    let thread = self
      .threads
      .get_mut(&id)
      .context(state_error::ThreadNotFound { id })?;

    ensure! {
      matches!(thread.commit, Some(CommitState::Committing { .. })),
      state_error::CommitNotPending { id },
    }

    Ok(thread)
  }

  fn create_project(
    &mut self,
    id: ProjectId,
    project: Project,
  ) -> Result<(), StateError> {
    ensure! {
      !self.projects.contains_key(&id),
      state_error::ProjectExists { id },
    }

    ensure! {
      !self.projects.values().any(|other| other.root == project.root),
      state_error::ProjectRootExists { root: project.root },
    }

    self.projects.insert(id, project);

    Ok(())
  }

  pub fn harnesses(&self) -> &BTreeMap<HarnessName, Probe> {
    &self.harnesses
  }

  fn idle_session(
    &mut self,
    id: SessionId,
  ) -> Result<&mut Session, StateError> {
    ensure! {
      !self.runs.values().any(|run| {
        run.session == Some(id) && run.state == RunState::Running
      }),
      state_error::SessionBusy { id },
    }

    self.running_session(id)
  }

  fn open_thread(&mut self, id: ThreadId) -> Result<&mut Thread, StateError> {
    let thread = self.thread(id)?;

    ensure! {
      thread.state == ThreadState::Open,
      state_error::ThreadClosed { id },
    }

    Ok(thread)
  }

  fn pending_approval(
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

  pub fn pending_approvals(
    &self,
  ) -> impl Iterator<Item = (&ApprovalId, &Approval)> {
    self
      .approvals
      .iter()
      .filter(|(_, approval)| approval.state == ApprovalState::Pending)
  }

  pub fn projects(&self) -> &BTreeMap<ProjectId, Project> {
    &self.projects
  }

  #[must_use]
  pub fn queue(&self, thread: ThreadId) -> Vec<(RunId, &Run)> {
    let mut queue = self
      .runs
      .iter()
      .filter(|(_, run)| run.thread == thread && run.state == RunState::Queued)
      .map(|(id, run)| (*id, run))
      .collect::<Vec<(RunId, &Run)>>();

    queue.sort_by_key(|(_, run)| !run.steer);

    queue
  }

  fn queued_run(&mut self, id: RunId) -> Result<&mut Run, StateError> {
    let run = self
      .runs
      .get_mut(&id)
      .context(state_error::RunNotFound { id })?;

    ensure! {
      run.state == RunState::Queued,
      state_error::RunNotQueued { id },
    }

    Ok(run)
  }

  fn running_run(&mut self, id: RunId) -> Result<&mut Run, StateError> {
    let run = self
      .runs
      .get_mut(&id)
      .context(state_error::RunNotFound { id })?;

    ensure! {
      run.state == RunState::Running,
      state_error::RunFinished { id },
    }

    Ok(run)
  }

  fn running_session(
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

  pub fn runs(&self) -> &BTreeMap<RunId, Run> {
    &self.runs
  }

  #[must_use]
  pub fn scratch(&self) -> Option<ProjectId> {
    self
      .projects
      .iter()
      .find(|(_, project)| project.scratch)
      .map(|(id, _)| *id)
  }

  pub fn sessions(&self) -> &BTreeMap<SessionId, Session> {
    &self.sessions
  }

  pub fn settings(&self) -> &Settings {
    &self.settings
  }

  pub fn tasks(&self) -> &BTreeMap<TaskId, Task> {
    &self.tasks
  }

  fn thread(&mut self, id: ThreadId) -> Result<&mut Thread, StateError> {
    self
      .threads
      .get_mut(&id)
      .context(state_error::ThreadNotFound { id })
  }

  pub fn threads(&self) -> &BTreeMap<ThreadId, Thread> {
    &self.threads
  }

  pub fn unread(&self, id: ThreadId) -> Option<RunId> {
    let viewed = self.threads.get(&id)?.viewed;

    self
      .runs
      .iter()
      .rfind(|(_, run)| {
        run.thread == id
          && !matches!(run.state, RunState::Queued | RunState::Running)
      })
      .map(|(run, _)| *run)
      .filter(|run| viewed < Some(*run))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[derive(Clone, Copy)]
  struct Ids {
    approval: ApprovalId,
    automation: AutomationId,
    project: ProjectId,
    run: RunId,
    session: SessionId,
    thread: ThreadId,
  }

  impl Ids {
    fn approval_requested(&self) -> Event {
      Event::ApprovalRequested {
        detail: ToolDetail {
          input: Some("foo".into()),
          kind: ToolKind::Execute,
          ..ToolDetail::default()
        },
        id: self.approval,
        input: false,
        options: vec![Self::option()],
        session: self.session,
        title: "baz".into(),
      }
    }

    fn approval_resolved(&self) -> Event {
      self.approval_selected("qux")
    }

    fn approval_selected(&self, option: &str) -> Event {
      Event::ApprovalResolved {
        id: self.approval,
        response: ApprovalResponse::Selected {
          option: option.into(),
        },
      }
    }

    fn automation_created(&self, destination: Destination) -> Event {
      Event::AutomationCreated {
        id: self.automation,
        next: Some(Timestamp::from(1)),
        spec: self.spec(destination),
      }
    }

    fn config() -> ConfigOption {
      ConfigOption {
        category: None,
        current: "bar".into(),
        id: "foo".into(),
        name: "baz".into(),
        values: Vec::new(),
      }
    }

    fn new() -> Self {
      Self {
        approval: ApprovalId::generate(),
        automation: AutomationId::generate(),
        project: ProjectId::generate(),
        run: RunId::generate(),
        session: SessionId::generate(),
        thread: ThreadId::generate(),
      }
    }

    fn option() -> ApprovalOption {
      ApprovalOption {
        id: "qux".into(),
        kind: ApprovalOptionKind::AllowOnce,
        name: "quux".into(),
      }
    }

    fn project_created(&self) -> Event {
      Event::ProjectCreated {
        id: self.project,
        name: "foo".into(),
        root: "/foo".into(),
      }
    }

    fn run_cancelled(&self) -> Event {
      Event::RunCancelled { id: self.run }
    }

    fn run_completed(&self) -> Event {
      Event::RunCompleted {
        id: self.run,
        stop_reason: StopReason::EndTurn,
        transcript: vec![Item::Message { text: "bar".into() }].into(),
      }
    }

    fn run_failed(&self) -> Event {
      Event::RunFailed {
        id: self.run,
        message: "bar".into(),
        transcript: Transcript::default(),
      }
    }

    fn run_queued(&self) -> Event {
      Event::RunQueued {
        attachments: Vec::new(),
        id: self.run,
        origin: Origin::User,
        prompt: "foo".into(),
        steer: false,
        thread: self.thread,
      }
    }

    fn run_started(&self) -> Event {
      Event::RunStarted {
        id: self.run,
        prompt: "foo".into(),
        session: self.session,
      }
    }

    fn session_ended(&self) -> Event {
      Event::SessionEnded { id: self.session }
    }

    fn session_started(&self) -> Event {
      Event::SessionStarted {
        capabilities: [Capability::Steer].into_iter().collect(),
        harness: "bar".parse().unwrap(),
        id: self.session,
        native: Some("foo".into()),
        thread: self.thread,
      }
    }

    fn spec(&self, destination: Destination) -> AutomationSpec {
      AutomationSpec {
        config: BTreeMap::new(),
        destination,
        harness: "foo".parse().unwrap(),
        project: self.project,
        prompt: "bar".into(),
        schedule: Schedule::Once {
          at: Timestamp::from(1),
        },
        title: "baz".into(),
      }
    }

    fn thread_closed(&self) -> Event {
      Event::ThreadClosed { id: self.thread }
    }

    fn thread_created(&self) -> Event {
      Event::ThreadCreated {
        id: self.thread,
        parent: None,
        pending: false,
        project: self.project,
        title: "bar".into(),
        worktree: "/baz".into(),
      }
    }

    fn thread_pinned(&self) -> Event {
      Event::ThreadPinned { id: self.thread }
    }
  }

  #[test]
  fn accessors() {
    let ids = Ids::new();

    let probe = Probe {
      account: None,
      auth: Vec::new(),
      message: None,
      options: Vec::new(),
      status: ProbeStatus::Ready,
      support: None,
      version: None,
    };

    let mut state = State::default();

    for event in [
      Event::HarnessProbed {
        harness: "foo".parse().unwrap(),
        probe: probe.clone(),
      },
      ids.project_created(),
      ids.thread_created(),
      ids.session_started(),
      ids.run_started(),
      ids.approval_requested(),
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(
      state.approvals().keys().collect::<Vec<_>>(),
      [&ids.approval],
    );

    assert_eq!(state.harnesses(), &[("foo".parse().unwrap(), probe)].into(),);

    assert_eq!(state.projects().keys().collect::<Vec<_>>(), [&ids.project]);

    assert_eq!(state.sessions().keys().collect::<Vec<_>>(), [&ids.session]);
  }

  #[test]
  fn apply() {
    let ids = Ids::new();

    let mut state = State::default();

    for event in [
      ids.project_created(),
      ids.thread_created(),
      ids.session_started(),
      ids.run_started(),
      Event::ItemUpdated {
        index: 0,
        item: Item::Message { text: "foo".into() },
        run: ids.run,
      },
      ids.approval_requested(),
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(
      state
        .pending_approvals()
        .map(|(id, _)| *id)
        .collect::<Vec<_>>(),
      [ids.approval],
    );

    for event in [
      ids.approval_resolved(),
      ids.run_completed(),
      Event::SessionCommands {
        commands: vec![SlashCommand {
          description: "foo".into(),
          hint: Some("bar".into()),
          name: "baz".into(),
        }],
        id: ids.session,
      },
      Event::SessionConfigured {
        id: ids.session,
        options: vec![Ids::config()],
      },
      Event::ThreadConfigured {
        id: ids.thread,
        option: "foo".into(),
        value: "bar".into(),
      },
      Event::ThreadRenamed {
        id: ids.thread,
        title: "qux".into(),
      },
      ids.thread_pinned(),
      Event::ThreadUnpinned { id: ids.thread },
      ids.session_ended(),
      ids.thread_closed(),
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(state.pending_approvals().count(), 0);

    assert_eq!(
      state,
      State {
        approvals: [(
          ids.approval,
          Approval {
            detail: ToolDetail {
              input: Some("foo".into()),
              kind: ToolKind::Execute,
              ..ToolDetail::default()
            },
            index: 1,
            input: false,
            options: vec![Ids::option()],
            run: Some(ids.run),
            session: ids.session,
            state: ApprovalState::Resolved {
              response: ApprovalResponse::Selected {
                option: "qux".into(),
              },
            },
            title: "baz".into(),
          },
        )]
        .into(),
        automations: BTreeMap::new(),
        harnesses: BTreeMap::new(),
        projects: [(
          ids.project,
          Project {
            name: "foo".into(),
            root: "/foo".into(),
            scratch: false,
          },
        )]
        .into(),
        runs: [(
          ids.run,
          Run {
            attachments: Vec::new(),
            changes: Vec::new(),
            checkpoint: None,
            end: None,
            origin: Origin::User,
            prompt: "foo".into(),
            rewound: false,
            session: Some(ids.session),
            state: RunState::Completed {
              stop_reason: StopReason::EndTurn,
            },
            steer: false,
            thread: ids.thread,
            transcript: vec![Item::Message { text: "bar".into() }].into(),
          },
        )]
        .into(),
        sessions: [(
          ids.session,
          Session {
            capabilities: [Capability::Steer].into_iter().collect(),
            commands: vec![SlashCommand {
              description: "foo".into(),
              hint: Some("bar".into()),
              name: "baz".into(),
            }],
            harness: "bar".parse().unwrap(),
            native: Some("foo".into()),
            options: vec![Ids::config()],
            state: SessionState::Ended,
            thread: ids.thread,
          },
        )]
        .into(),
        settings: Settings::default(),
        tasks: BTreeMap::new(),
        threads: [(
          ids.thread,
          Thread {
            base: None,
            branch: None,
            changes: Vec::new(),
            commit: None,
            config: [("foo".into(), "bar".into())].into(),
            harness: Some("bar".parse().unwrap()),
            parent: None,
            paused: false,
            pinned: false,
            project: ids.project,
            remote: None,
            state: ThreadState::Closed,
            title: "qux".into(),
            uncommitted: false,
            viewed: None,
            worktree: "/baz".into(),
            worktree_state: WorktreeState::Ready,
          },
        )]
        .into(),
      },
    );
  }

  #[test]
  fn approval_outside_run() {
    let ids = Ids::new();

    let mut state = State::default();

    for event in [
      ids.project_created(),
      ids.thread_created(),
      ids.session_started(),
      ids.run_started(),
      ids.run_completed(),
      ids.approval_requested(),
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(
      state.approvals()[&ids.approval],
      Approval {
        detail: ToolDetail {
          input: Some("foo".into()),
          kind: ToolKind::Execute,
          ..ToolDetail::default()
        },
        index: 0,
        input: false,
        options: vec![Ids::option()],
        run: None,
        session: ids.session,
        state: ApprovalState::Pending,
        title: "baz".into(),
      },
    );
  }

  #[test]
  fn automation() {
    let ids = Ids::new();

    let id = ids.automation;

    let mut state = State::default();

    for event in [
      ids.project_created(),
      ids.thread_created(),
      ids.automation_created(Destination::NewThread),
      Event::AutomationPaused { id },
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(
      state.automations()[&id],
      Automation {
        next: None,
        paused: true,
        runs: Vec::new(),
        skipped: None,
        spec: ids.spec(Destination::NewThread),
      },
    );

    for event in [
      Event::AutomationResumed {
        id,
        next: Some(Timestamp::from(2)),
      },
      Event::AutomationSkipped {
        id,
        next: Some(Timestamp::from(3)),
        reason: "foo".into(),
      },
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(
      state.automations()[&id],
      Automation {
        next: Some(Timestamp::from(3)),
        paused: false,
        runs: Vec::new(),
        skipped: Some("foo".into()),
        spec: ids.spec(Destination::NewThread),
      },
    );

    let destination = Destination::Thread { thread: ids.thread };

    for event in [
      ids.run_queued(),
      Event::AutomationTriggered {
        id,
        next: Some(Timestamp::from(4)),
        run: ids.run,
        thread: ids.thread,
      },
      Event::AutomationUpdated {
        id,
        next: Some(Timestamp::from(5)),
        spec: ids.spec(destination),
      },
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(
      state.automations()[&id],
      Automation {
        next: Some(Timestamp::from(5)),
        paused: false,
        runs: vec![ids.run],
        skipped: None,
        spec: ids.spec(destination),
      },
    );

    state.apply(&Event::AutomationDeleted { id }).unwrap();

    assert!(state.automations().is_empty());
  }

  #[test]
  fn failed_run_keeps_transcript() {
    let ids = Ids::new();

    let transcript =
      Transcript::from(vec![Item::Message { text: "bar".into() }]);

    let mut state = State::default();

    for event in [
      ids.project_created(),
      ids.thread_created(),
      ids.session_started(),
      ids.run_started(),
      Event::RunFailed {
        id: ids.run,
        message: "baz".into(),
        transcript: transcript.clone(),
      },
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(state.runs()[&ids.run].transcript, transcript);
  }

  #[test]
  fn pause() {
    let ids = Ids::new();

    let mut state = State::default();

    for event in [ids.project_created(), ids.thread_created()] {
      state.apply(&event).unwrap();
    }

    for (event, paused) in [
      (Event::QueuePaused { thread: ids.thread }, true),
      (Event::QueueResumed { thread: ids.thread }, false),
    ] {
      state.apply(&event).unwrap();
      assert_eq!(state.threads()[&ids.thread].paused, paused);
    }
  }

  #[test]
  fn pin() {
    let ids = Ids::new();

    let mut state = State::default();

    for event in [
      ids.project_created(),
      ids.thread_created(),
      ids.thread_pinned(),
    ] {
      state.apply(&event).unwrap();
    }

    assert!(state.threads()[&ids.thread].pinned);

    state.apply(&ids.thread_closed()).unwrap();

    assert!(!state.threads()[&ids.thread].pinned);
  }

  #[test]
  fn queue() {
    #[track_caller]
    fn case(events: &[fn(&Ids) -> Event], state: RunState, started: bool) {
      let ids = Ids::new();

      let mut actual = State::default();

      for event in [
        Ids::project_created,
        Ids::thread_created,
        Ids::session_started,
        Ids::run_queued,
      ]
      .iter()
      .chain(events)
      {
        actual.apply(&event(&ids)).unwrap();
      }

      assert_eq!(
        actual.runs()[&ids.run],
        Run {
          attachments: Vec::new(),
          changes: Vec::new(),
          checkpoint: None,
          end: None,
          origin: Origin::User,
          prompt: "foo".into(),
          rewound: false,
          session: started.then_some(ids.session),
          state,
          steer: false,
          thread: ids.thread,
          transcript: Transcript::default(),
        },
      );
    }

    case(&[], RunState::Queued, false);

    case(&[Ids::run_cancelled], RunState::Cancelled, false);

    case(
      &[Ids::run_failed],
      RunState::Failed {
        message: "bar".into(),
      },
      false,
    );

    case(&[Ids::run_started], RunState::Running, true);

    case(
      &[Ids::run_started, Ids::run_failed],
      RunState::Failed {
        message: "bar".into(),
      },
      true,
    );
  }

  #[test]
  fn rewind() {
    let earlier = RunId::generate();

    let ids = Ids::new();

    let later = Ids {
      run: RunId::generate(),
      ..ids
    };

    let elsewhere = Ids {
      run: RunId::generate(),
      session: SessionId::generate(),
      thread: ThreadId::generate(),
      ..ids
    };

    let mut state = State::default();

    for event in [
      ids.project_created(),
      ids.thread_created(),
      ids.session_started(),
      Event::RunStarted {
        id: earlier,
        prompt: "foo".into(),
        session: ids.session,
      },
      Event::RunFailed {
        id: earlier,
        message: "bar".into(),
        transcript: Transcript::default(),
      },
      ids.run_queued(),
      Event::RunCheckpointed {
        checkpoint: "baz".into(),
        id: ids.run,
      },
      ids.run_started(),
      Event::RunDiffed {
        checkpoint: "qux".into(),
        files: vec![FileChange {
          additions: 1,
          deletions: 2,
          path: "foo".into(),
        }],
        id: ids.run,
      },
      ids.run_completed(),
      later.run_started(),
      later.run_completed(),
      elsewhere.thread_created(),
      elsewhere.session_started(),
      elsewhere.run_started(),
      elsewhere.run_completed(),
      Event::ThreadRewound {
        run: ids.run,
        thread: ids.thread,
      },
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(
      state.runs()[&ids.run],
      Run {
        attachments: Vec::new(),
        changes: vec![FileChange {
          additions: 1,
          deletions: 2,
          path: "foo".into(),
        }],
        checkpoint: Some("baz".into()),
        end: Some("qux".into()),
        origin: Origin::User,
        prompt: "foo".into(),
        rewound: true,
        session: Some(ids.session),
        state: RunState::Completed {
          stop_reason: StopReason::EndTurn,
        },
        steer: false,
        thread: ids.thread,
        transcript: vec![Item::Message { text: "bar".into() }].into(),
      },
    );

    assert_eq!(
      state
        .runs()
        .iter()
        .map(|(id, run)| (*id, run.rewound))
        .collect::<Vec<(RunId, bool)>>(),
      [
        (earlier, false),
        (ids.run, true),
        (later.run, true),
        (elsewhere.run, false),
      ],
    );

    assert_eq!(state.sessions()[&ids.session].native, None);

    assert_eq!(
      state.sessions()[&elsewhere.session].native,
      Some("foo".into()),
    );
  }

  #[test]
  fn steer() {
    let ids = Ids::new();

    let (queued, steered) = (RunId::generate(), RunId::generate());

    let mut state = State::default();

    for event in [
      ids.project_created(),
      ids.thread_created(),
      ids.session_started(),
      ids.run_queued(),
      ids.run_started(),
      Event::RunQueued {
        attachments: Vec::new(),
        id: queued,
        origin: Origin::User,
        prompt: "foo".into(),
        steer: false,
        thread: ids.thread,
      },
      Event::RunQueued {
        attachments: Vec::new(),
        id: steered,
        origin: Origin::User,
        prompt: "bar".into(),
        steer: true,
        thread: ids.thread,
      },
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(
      state
        .queue(ids.thread)
        .into_iter()
        .map(|(id, run)| (id, run.steer))
        .collect::<Vec<(RunId, bool)>>(),
      [(steered, true), (queued, false)],
    );
  }

  #[test]
  fn task() {
    let ids = Ids::new();

    let (child, task, wake) =
      (ThreadId::generate(), TaskId::generate(), RunId::generate());

    let mut state = State::default();

    for event in [
      ids.project_created(),
      ids.thread_created(),
      Event::ThreadCreated {
        id: child,
        parent: Some(ids.thread),
        pending: false,
        project: ids.project,
        title: "foo".into(),
        worktree: "/baz".into(),
      },
      Event::RunQueued {
        attachments: Vec::new(),
        id: ids.run,
        origin: Origin::Task { task },
        prompt: "foo".into(),
        steer: false,
        thread: child,
      },
      Event::TaskCreated {
        child,
        id: task,
        parent: ids.thread,
        parent_run: None,
        run: ids.run,
        title: "foo".into(),
      },
      Event::TaskEnded {
        id: task,
        state: TaskState::Completed {
          result: "bar".into(),
        },
        wake: Some(wake),
      },
      Event::TaskAcknowledged { id: task },
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(state.threads()[&child].parent, Some(ids.thread));

    assert_eq!(
      state.tasks()[&task],
      Task {
        acknowledged: true,
        child,
        parent: ids.thread,
        parent_run: None,
        run: ids.run,
        state: TaskState::Completed {
          result: "bar".into(),
        },
        title: "foo".into(),
        wake: Some(wake),
      },
    );

    for (state_, expected) in [
      (TaskState::Cancelled, format!("task `{task}` already ended")),
      (
        TaskState::Running,
        format!("task `{task}` cannot end as running"),
      ),
    ] {
      assert_eq!(
        state
          .clone()
          .apply(&Event::TaskEnded {
            id: task,
            state: state_,
            wake: None,
          })
          .unwrap_err()
          .to_string(),
        expected,
      );
    }
  }

  #[test]
  fn unread() {
    let ids = Ids::new();

    let mut state = State::default();

    for event in [
      ids.project_created(),
      ids.thread_created(),
      ids.session_started(),
      ids.run_started(),
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(state.unread(ids.thread), None);

    state.apply(&ids.run_completed()).unwrap();

    assert_eq!(state.unread(ids.thread), Some(ids.run));

    let other = RunId::generate();

    assert_eq!(
      state
        .apply(&Event::ThreadViewed {
          run: other,
          thread: ids.thread,
        })
        .unwrap_err()
        .to_string(),
      format!("run `{other}` not found"),
    );

    state
      .apply(&Event::ThreadViewed {
        run: ids.run,
        thread: ids.thread,
      })
      .unwrap();

    assert_eq!(state.unread(ids.thread), None);
  }

  #[test]
  fn worktree_changed() {
    let ids = Ids::new();

    let mut state = State::default();

    let files = vec![FileChange {
      additions: 1,
      deletions: 2,
      path: "foo".into(),
    }];

    for event in [
      ids.project_created(),
      Event::ThreadCreated {
        id: ids.thread,
        parent: None,
        pending: true,
        project: ids.project,
        title: "bar".into(),
        worktree: "/baz".into(),
      },
      Event::WorktreeAdded {
        base: Some("qux".into()),
        branch: Some("quux".into()),
        remote: Some("corge".into()),
        thread: ids.thread,
      },
      Event::WorktreeChanged {
        files: files.clone(),
        thread: ids.thread,
        uncommitted: true,
      },
    ] {
      state.apply(&event).unwrap();
    }

    let thread = &state.threads()[&ids.thread];

    assert_eq!(thread.base.as_deref(), Some("qux"));

    assert_eq!(thread.branch.as_deref(), Some("quux"));

    assert_eq!(thread.remote.as_deref(), Some("corge"));

    assert_eq!(thread.changes, files);

    assert!(thread.uncommitted);
  }

  #[test]
  fn worktree() {
    #[track_caller]
    fn case(event: fn(ThreadId) -> Event, expected: &WorktreeState) {
      let ids = Ids::new();

      let mut state = State::default();

      for event in [
        ids.project_created(),
        Event::ThreadCreated {
          id: ids.thread,
          parent: None,
          pending: true,
          project: ids.project,
          title: "bar".into(),
          worktree: "/baz".into(),
        },
      ] {
        state.apply(&event).unwrap();
      }

      assert_eq!(
        state.threads()[&ids.thread].worktree_state,
        WorktreeState::Adding,
      );

      let event = event(ids.thread);

      state.apply(&event).unwrap();

      assert_eq!(state.threads()[&ids.thread].worktree_state, *expected);

      assert_eq!(
        state.apply(&event).unwrap_err().to_string(),
        format!("thread `{}` has no worktree being added", ids.thread),
      );
    }

    case(
      |thread| Event::WorktreeAdded {
        base: None,
        branch: None,
        remote: None,
        thread,
      },
      &WorktreeState::Ready,
    );

    case(
      |thread| Event::WorktreeFailed {
        message: "foo".into(),
        thread,
      },
      &WorktreeState::Failed {
        message: "foo".into(),
      },
    );

    let ids = Ids::new();

    let mut state = State::default();

    for event in [
      ids.project_created(),
      Event::ThreadCreated {
        id: ids.thread,
        parent: None,
        pending: true,
        project: ids.project,
        title: "bar".into(),
        worktree: "/baz".into(),
      },
      Event::WorktreeSetup {
        command: "foo".into(),
        thread: ids.thread,
      },
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(
      state.threads()[&ids.thread].worktree_state,
      WorktreeState::Setup {
        command: "foo".into(),
      },
    );

    state
      .apply(&Event::WorktreeAdded {
        base: None,
        branch: None,
        remote: None,
        thread: ids.thread,
      })
      .unwrap();

    assert_eq!(
      state.threads()[&ids.thread].worktree_state,
      WorktreeState::Ready,
    );
  }

  #[test]
  fn check() {
    #[track_caller]
    fn case(events: &[Event], expected: Option<&str>) {
      let mut state = State::default();

      for event in events {
        state.apply(event).unwrap();
      }

      assert_eq!(
        state
          .check()
          .err()
          .map(|error| error.to_string())
          .as_deref(),
        expected,
      );
    }

    let ids = Ids::new();

    let other = Ids {
      run: RunId::generate(),
      session: SessionId::generate(),
      ..ids
    };

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        ids.run_started(),
        ids.approval_requested(),
      ],
      None,
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        ids.approval_requested(),
      ],
      Some(&format!(
        "approval `{}` is pending outside a running run",
        ids.approval,
      )),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        other.session_started(),
        ids.run_started(),
        other.run_started(),
      ],
      Some(&format!(
        "thread `{}` has more than one running run",
        ids.thread,
      )),
    );
  }

  #[test]
  fn commit() {
    let ids = Ids::new();

    let other = ThreadId::generate();

    let mut state = State::default();

    let committing = Event::WorktreeCommitting {
      message: "foo".into(),
      push: true,
      thread: ids.thread,
    };

    for event in [
      ids.project_created(),
      ids.thread_created(),
      Event::ThreadCreated {
        id: other,
        parent: Some(ids.thread),
        pending: false,
        project: ids.project,
        title: "qux".into(),
        worktree: "/baz".into(),
      },
      Event::WorktreeChanged {
        files: Vec::new(),
        thread: ids.thread,
        uncommitted: true,
      },
      Event::WorktreeChanged {
        files: Vec::new(),
        thread: other,
        uncommitted: true,
      },
      committing.clone(),
    ] {
      state.apply(&event).unwrap();
    }

    assert_eq!(
      state.threads()[&ids.thread].commit,
      Some(CommitState::Committing { push: true }),
    );

    state
      .apply(&Event::WorktreeCommitted {
        commit: "bar".into(),
        pushed: true,
        thread: ids.thread,
      })
      .unwrap();

    assert_eq!(
      state.threads()[&ids.thread].commit,
      Some(CommitState::Committed {
        commit: "bar".into(),
        pushed: true,
      }),
    );

    assert_eq!(
      state
        .threads()
        .values()
        .map(|thread| thread.uncommitted)
        .collect::<Vec<bool>>(),
      [false, false],
    );

    for event in [
      Event::WorktreeChanged {
        files: Vec::new(),
        thread: other,
        uncommitted: true,
      },
      committing,
      Event::WorktreeCommitFailed {
        commit: Some("qux".into()),
        message: "baz".into(),
        thread: ids.thread,
      },
    ] {
      state.apply(&event).unwrap();
    }

    assert!(!state.threads()[&other].uncommitted);

    assert_eq!(
      state.threads()[&ids.thread].commit,
      Some(CommitState::Failed {
        message: "baz".into(),
      }),
    );
  }

  #[test]
  fn errors() {
    #[track_caller]
    fn case(events: &[Event], expected: &str) {
      let mut state = State::default();

      let (last, rest) = events.split_last().unwrap();

      for event in rest {
        state.apply(event).unwrap();
      }

      let before = state.clone();

      assert_eq!(state.apply(last).unwrap_err().to_string(), expected);

      assert_eq!(state, before);
    }

    let ids = Ids::new();

    let Ids {
      approval,
      automation,
      project,
      run,
      session,
      thread,
    } = ids;

    let other = Ids {
      project: ProjectId::generate(),
      run: RunId::generate(),
      ..ids
    };

    case(
      &[ids.project_created(), ids.project_created()],
      &format!("project `{project}` already exists"),
    );

    case(
      &[ids.project_created(), other.project_created()],
      "project already exists at `/foo`",
    );

    case(
      &[
        Event::ScratchCreated {
          id: ids.project,
          root: "/foo".into(),
        },
        Event::ScratchCreated {
          id: other.project,
          root: "/bar".into(),
        },
      ],
      &format!("scratch project `{project}` already exists"),
    );

    case(
      &[ids.thread_created()],
      &format!("project `{project}` not found"),
    );

    case(
      &[Event::SettingChanged {
        key: SettingKey::Harness,
        scope: Scope::Project(project),
        value: None,
      }],
      &format!("project `{project}` not found"),
    );

    case(
      &[
        ids.project_created(),
        Event::SettingChanged {
          key: SettingKey::Reprobe,
          scope: Scope::Project(project),
          value: None,
        },
      ],
      &format!(
        "setting `harness.reprobe` cannot be set in scope `project:{project}`"
      ),
    );

    case(
      &[Event::SettingChanged {
        key: SettingKey::Reprobe,
        scope: Scope::Global,
        value: Some("foo".into()),
      }],
      "setting `harness.reprobe` must be a whole number of minutes from 1, \
      not `foo`",
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        ids.run_started(),
        ids.run_completed(),
        ids.run_started(),
      ],
      &format!("run `{run}` already exists"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        ids.run_started(),
        ids.run_completed(),
        ids.run_failed(),
      ],
      &format!("run `{run}` already finished"),
    );

    case(&[ids.run_completed()], &format!("run `{run}` not found"));

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.run_queued(),
        ids.run_queued(),
      ],
      &format!("run `{run}` already exists"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.run_queued(),
        ids.run_cancelled(),
        ids.run_cancelled(),
      ],
      &format!("run `{run}` is not queued"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.run_queued(),
        ids.run_cancelled(),
        ids.run_failed(),
      ],
      &format!("run `{run}` already finished"),
    );

    let elsewhere = Ids {
      thread: ThreadId::generate(),
      ..ids
    };

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        elsewhere.thread_created(),
        elsewhere.run_queued(),
        ids.run_started(),
      ],
      &format!(
        "session `{session}` does not belong to thread `{}`",
        elsewhere.thread,
      ),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        ids.run_started(),
        other.run_started(),
      ],
      &format!("session `{session}` has a running run"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        ids.run_started(),
        ids.session_ended(),
      ],
      &format!("session `{session}` has a running run"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        ids.approval_requested(),
        ids.approval_requested(),
      ],
      &format!("approval `{approval}` already exists"),
    );

    case(
      &[ids.approval_resolved()],
      &format!("approval `{approval}` not found"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        ids.approval_requested(),
        ids.approval_selected("foo"),
      ],
      &format!("approval `{approval}` has no option `foo`"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        ids.approval_requested(),
        ids.approval_resolved(),
        ids.approval_resolved(),
      ],
      &format!("approval `{approval}` already resolved"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        ids.approval_requested(),
        Event::ApprovalExpired {
          id: ids.approval,
          reason: "foo".into(),
        },
        ids.approval_resolved(),
      ],
      &format!("approval `{approval}` expired"),
    );

    case(
      &[ids.approval_requested()],
      &format!("session `{session}` not found"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        ids.session_ended(),
        ids.approval_requested(),
      ],
      &format!("session `{session}` already ended"),
    );

    case(
      &[ids.session_ended()],
      &format!("session `{session}` not found"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        ids.session_ended(),
        ids.session_ended(),
      ],
      &format!("session `{session}` already ended"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        ids.session_started(),
      ],
      &format!("session `{session}` already exists"),
    );

    case(
      &[ids.session_started()],
      &format!("thread `{thread}` not found"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.thread_closed(),
        ids.session_started(),
      ],
      &format!("thread `{thread}` is closed"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.thread_closed(),
        ids.thread_closed(),
      ],
      &format!("thread `{thread}` is closed"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        ids.thread_closed(),
      ],
      &format!("thread `{thread}` has running sessions"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.thread_created(),
      ],
      &format!("thread `{thread}` already exists"),
    );

    case(
      &[Event::ThreadRenamed {
        id: thread,
        title: "foo".into(),
      }],
      &format!("thread `{thread}` not found"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        Event::ThreadRenamed {
          id: thread,
          title: " ".into(),
        },
      ],
      &format!("thread `{thread}` title is empty"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.thread_closed(),
        ids.thread_pinned(),
      ],
      &format!("thread `{thread}` is closed"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.thread_pinned(),
        ids.thread_pinned(),
      ],
      &format!("thread `{thread}` is already pinned"),
    );

    case(
      &[Event::ThreadUnpinned { id: thread }],
      &format!("thread `{thread}` not found"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        Event::ThreadUnpinned { id: thread },
      ],
      &format!("thread `{thread}` is not pinned"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        Event::QueuePaused { thread },
        Event::QueuePaused { thread },
      ],
      &format!("thread `{thread}` queue is already paused"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        Event::QueueResumed { thread },
      ],
      &format!("thread `{thread}` queue is not paused"),
    );

    let rewound = Event::ThreadRewound { run, thread };

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        elsewhere.thread_created(),
        elsewhere.run_queued(),
        elsewhere.run_cancelled(),
        rewound.clone(),
      ],
      &format!("run `{run}` not found"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.run_queued(),
        ids.run_cancelled(),
        rewound.clone(),
        rewound.clone(),
      ],
      &format!("run `{run}` is already rewound"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.run_queued(),
        rewound.clone(),
      ],
      &format!("thread `{thread}` has a queued or running run"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.run_queued(),
        ids.run_cancelled(),
        ids.thread_closed(),
        rewound,
      ],
      &format!("thread `{thread}` is closed"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        ids.run_started(),
        Event::RunCheckpointed {
          checkpoint: "foo".into(),
          id: run,
        },
      ],
      &format!("run `{run}` is not queued"),
    );

    let diffed = Event::RunDiffed {
      checkpoint: "foo".into(),
      files: Vec::new(),
      id: run,
    };

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        ids.run_started(),
        diffed.clone(),
      ],
      &format!("run `{run}` has no checkpoint"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        ids.session_started(),
        ids.run_queued(),
        Event::RunCheckpointed {
          checkpoint: "foo".into(),
          id: run,
        },
        ids.run_started(),
        diffed.clone(),
        diffed,
      ],
      &format!("run `{run}` already has an end checkpoint"),
    );

    let committing = Event::WorktreeCommitting {
      message: "foo".into(),
      push: false,
      thread,
    };

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        committing.clone(),
        committing.clone(),
      ],
      &format!("thread `{thread}` already has a commit in progress"),
    );

    case(
      &[
        ids.project_created(),
        ids.thread_created(),
        Event::WorktreeCommitFailed {
          commit: None,
          message: "bar".into(),
          thread,
        },
      ],
      &format!("thread `{thread}` has no commit in progress"),
    );

    case(
      &[
        ids.project_created(),
        Event::ThreadCreated {
          id: thread,
          parent: None,
          pending: true,
          project,
          title: "bar".into(),
          worktree: "/baz".into(),
        },
        committing,
      ],
      &format!("thread `{thread}` has no ready worktree"),
    );
    let elsewhere = Ids {
      project: ProjectId::generate(),
      thread: ThreadId::generate(),
      ..ids
    };

    let destination = Destination::Thread { thread };

    let sibling = Ids {
      thread: ThreadId::generate(),
      ..ids
    };

    let empty = |title: &str, prompt: &str| Event::AutomationCreated {
      id: automation,
      next: None,
      spec: AutomationSpec {
        prompt: prompt.into(),
        title: title.into(),
        ..ids.spec(Destination::NewThread)
      },
    };

    for (events, expected) in [
      (
        vec![
          ids.project_created(),
          ids.automation_created(Destination::NewThread),
          ids.automation_created(Destination::NewThread),
        ],
        format!("automation `{automation}` already exists"),
      ),
      (
        vec![ids.project_created(), empty(" ", "bar")],
        format!("automation `{automation}` title is empty"),
      ),
      (
        vec![ids.project_created(), empty("foo", " ")],
        format!("automation `{automation}` prompt is empty"),
      ),
      (
        vec![ids.automation_created(Destination::NewThread)],
        format!("project `{project}` not found"),
      ),
      (
        vec![ids.project_created(), ids.automation_created(destination)],
        format!("thread `{thread}` not found"),
      ),
      (
        vec![
          ids.project_created(),
          ids.thread_created(),
          ids.thread_closed(),
          ids.automation_created(destination),
        ],
        format!("thread `{thread}` is closed"),
      ),
      (
        vec![
          ids.project_created(),
          Event::ProjectCreated {
            id: elsewhere.project,
            name: "foo".into(),
            root: "/bar".into(),
          },
          elsewhere.thread_created(),
          ids.automation_created(Destination::Thread {
            thread: elsewhere.thread,
          }),
        ],
        format!(
          "thread `{}` is not in project `{project}`",
          elsewhere.thread,
        ),
      ),
      (
        vec![Event::AutomationPaused { id: automation }],
        format!("automation `{automation}` not found"),
      ),
      (
        vec![
          ids.project_created(),
          ids.automation_created(Destination::NewThread),
          Event::AutomationPaused { id: automation },
          Event::AutomationPaused { id: automation },
        ],
        format!("automation `{automation}` is already paused"),
      ),
      (
        vec![
          ids.project_created(),
          ids.automation_created(Destination::NewThread),
          Event::AutomationResumed {
            id: automation,
            next: None,
          },
        ],
        format!("automation `{automation}` is not paused"),
      ),
      (
        vec![
          ids.project_created(),
          ids.thread_created(),
          sibling.thread_created(),
          ids.run_queued(),
          ids.automation_created(Destination::NewThread),
          Event::AutomationTriggered {
            id: automation,
            next: None,
            run,
            thread: sibling.thread,
          },
        ],
        format!("run `{run}` not found"),
      ),
      (
        vec![
          ids.project_created(),
          ids.thread_created(),
          ids.run_queued(),
          Event::AutomationTriggered {
            id: automation,
            next: None,
            run,
            thread,
          },
        ],
        format!("automation `{automation}` not found"),
      ),
      (
        vec![
          ids.project_created(),
          Event::AutomationUpdated {
            id: automation,
            next: None,
            spec: ids.spec(Destination::NewThread),
          },
        ],
        format!("automation `{automation}` not found"),
      ),
      (
        vec![
          ids.project_created(),
          ids.automation_created(Destination::NewThread),
          Event::AutomationUpdated {
            id: automation,
            next: None,
            spec: ids.spec(destination),
          },
        ],
        format!("thread `{thread}` not found"),
      ),
      (
        vec![Event::AutomationDeleted { id: automation }],
        format!("automation `{automation}` not found"),
      ),
    ] {
      case(&events, &expected);
    }
  }

  #[test]
  fn settings() {
    #[track_caller]
    fn change(state: &mut State, scope: Scope, key: &SettingKey, value: &str) {
      state
        .apply(&Event::SettingChanged {
          key: key.clone(),
          scope,
          value: (!value.is_empty()).then(|| key.value(value)),
        })
        .unwrap();
    }

    fn resolved(
      entries: &[(&SettingKey, &str, Option<Scope>)],
    ) -> BTreeMap<SettingKey, Resolved> {
      entries
        .iter()
        .map(|(key, value, source)| {
          (
            (*key).clone(),
            Resolved {
              source: *source,
              value: key.value(value),
            },
          )
        })
        .collect()
    }

    let ids = Ids::new();

    let other = ProjectId::generate();

    let (global, project) = (Scope::Global, Scope::Project(ids.project));

    let (foo, bar) = (
      "foo".parse::<HarnessName>().unwrap(),
      "bar".parse::<HarnessName>().unwrap(),
    );

    let option = |harness: &HarnessName, option: &str| SettingKey::Option {
      harness: harness.clone(),
      option: option.into(),
    };

    let (harness, reprobe) = (SettingKey::Harness, SettingKey::Reprobe);

    let (foo_baz, foo_qux, bar_baz) = (
      option(&foo, "baz"),
      option(&foo, "qux"),
      option(&bar, "baz"),
    );

    let mut state = State::default();

    for event in [
      ids.project_created(),
      Event::ProjectCreated {
        id: other,
        name: "bar".into(),
        root: "/bar".into(),
      },
    ] {
      state.apply(&event).unwrap();
    }

    let settings = state.settings();

    assert_eq!(
      settings.harness(Some(ids.project)),
      "claude-code".parse().unwrap()
    );

    assert_eq!(settings.config(Some(ids.project), &foo), BTreeMap::new());

    assert_eq!(settings.reprobe(), Duration::from_mins(5));

    assert_eq!(settings.resolve(project, &foo_baz), None);

    assert_eq!(
      settings.resolved(project),
      resolved(&[(&harness, "claude-code", None), (&reprobe, "5", None)]),
    );

    change(&mut state, global, &harness, "foo");

    change(&mut state, global, &foo_baz, "a");

    change(&mut state, global, &foo_qux, "b");

    change(&mut state, global, &bar_baz, "c");

    change(&mut state, project, &harness, "bar");

    change(&mut state, project, &foo_qux, "d");

    change(&mut state, global, &reprobe, "2");

    let settings = state.settings();

    assert_eq!(settings.harness(None), foo);

    assert_eq!(settings.harness(Some(ids.project)), bar);

    assert_eq!(settings.harness(Some(other)), foo);

    assert_eq!(
      settings.config(Some(ids.project), &foo),
      [("baz".into(), "a".into()), ("qux".into(), "d".into())].into(),
    );

    assert_eq!(
      settings.config(Some(other), &foo),
      [("baz".into(), "a".into()), ("qux".into(), "b".into())].into(),
    );

    assert_eq!(
      settings.config(Some(ids.project), &bar),
      [("baz".into(), "c".into())].into(),
    );

    assert_eq!(settings.reprobe(), Duration::from_mins(2));

    assert_eq!(settings.get(project, &harness), Some(&"bar".into()));

    assert_eq!(settings.get(project, &reprobe), None);

    assert_eq!(
      settings.resolved(project),
      resolved(&[
        (&harness, "bar", Some(project)),
        (&bar_baz, "c", Some(global)),
        (&foo_baz, "a", Some(global)),
        (&foo_qux, "d", Some(project)),
        (&reprobe, "2", Some(global)),
      ]),
    );

    change(&mut state, project, &harness, "");

    change(&mut state, project, &foo_qux, "");

    change(&mut state, global, &bar_baz, "");

    change(&mut state, global, &reprobe, "");

    assert_eq!(
      state.settings().resolved(project),
      resolved(&[
        (&harness, "foo", Some(global)),
        (&foo_baz, "a", Some(global)),
        (&foo_qux, "b", Some(global)),
        (&reprobe, "5", None),
      ]),
    );
  }
}
