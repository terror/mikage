use super::*;

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
  approvals: Approvals,
  automations: BTreeMap<AutomationId, Automation>,
  cleanup: Option<Cleanup>,
  clones: BTreeMap<CloneId, ProjectClone>,
  contexts: BTreeMap<ThreadId, ContextWindow>,
  harnesses: BTreeMap<HarnessName, Probe>,
  projects: BTreeMap<ProjectId, Project>,
  quotas: BTreeMap<HarnessName, QuotaEntry>,
  runs: Runs,
  sessions: BTreeMap<SessionId, Session>,
  settings: Settings,
  tasks: BTreeMap<TaskId, Task>,
  threads: BTreeMap<ThreadId, Thread>,
  usage: Vec<UsageEntry>,
}

impl State {
  const SESSION_ENDED: &str = "session ended";

  #[must_use]
  pub fn active(&self, thread: ThreadId) -> bool {
    self.runs_of(thread).any(|(_, run)| run.state.is_active())
  }

  #[must_use]
  pub fn active_at(&self, thread: ThreadId) -> Option<i64> {
    self
      .runs_of(thread)
      .filter_map(|(id, _)| id.unix_ms())
      .chain(thread.unix_ms())
      .max()
  }

  #[must_use]
  pub fn activity(&self, thread: ThreadId) -> Option<Timestamp> {
    self
      .runs_of(thread)
      .filter_map(|(_, run)| run.ended)
      .chain(self.active_at(thread).map(Timestamp::from))
      .max()
  }

  fn adding_worktree(
    &mut self,
    id: ThreadId,
  ) -> Result<&mut Thread, StateError> {
    let thread = self.thread_mut(id)?;

    ensure! {
      thread.worktree_state.pending()
        || thread.worktree_state == WorktreeState::Removed,
      state_error::WorktreeNotAdding { id },
    }

    Ok(thread)
  }

  pub fn apply(&mut self, event: &Event) -> Result<(), StateError> {
    match event {
      Event::ApprovalExpired { id, reason } => {
        self.approval_expired(*id, reason)?;
      }
      Event::ApprovalRequested {
        detail,
        id,
        input,
        options,
        session,
        title,
      } => {
        self
          .approval_requested(detail, *id, *input, options, *session, title)?;
      }
      Event::ApprovalResolved { id, response } => {
        self.approval_resolved(*id, response)?;
      }
      Event::AutomationCreated {
        id,
        next,
        spec,
        thread,
      } => self.automation_created(*id, *next, spec, *thread)?,
      Event::AutomationDeleted { id } => {
        self
          .automations
          .remove(id)
          .context(state_error::AutomationNotFound { id: *id })?;
      }
      Event::AutomationPaused { id } => self.automation_paused(*id)?,
      Event::AutomationResumed { id, next } => {
        self.automation_resumed(*id, *next)?;
      }
      Event::AutomationSkipped { id, next, reason } => {
        self.automation_skipped(*id, *next, reason)?;
      }
      Event::AutomationThreaded { id, thread } => {
        self.automation_threaded(*id, *thread)?;
      }
      Event::AutomationTriggered {
        id,
        next,
        run,
        thread,
      } => self.automation_triggered(*id, *next, *run, *thread)?,
      Event::AutomationUpdated { id, next, spec } => {
        self.automation_updated(*id, *next, spec)?;
      }
      Event::CleanupStarted {
        entries,
        id,
        threads,
      } => self.cleanup_started(entries, *id, threads)?,
      Event::CloneCancelled { id } => {
        self
          .clones
          .remove(id)
          .context(state_error::CloneNotFound { id: *id })?;
      }
      Event::CloneFailed { id, message } => {
        self.cloning(*id)?.state = CloneState::Failed {
          message: message.clone(),
        };
      }
      Event::CloneFinished { id, project } => {
        self.clone_finished(*id, *project)?;
      }
      Event::CloneProgressed { id, percent, stage } => {
        self.cloning(*id)?.state = CloneState::Cloning {
          percent: *percent,
          stage: *stage,
        };
      }
      Event::CloneStarted { id, root, url } => {
        self.clone_started(*id, root, url)?;
      }
      Event::HarnessProbed { harness, probe } => {
        self.harnesses.insert(harness.clone(), probe.clone());
      }
      Event::HarnessRemoved { harness } => {
        self.harnesses.remove(harness);
      }
      Event::ItemUpdated { index, item, run } => {
        self.item_updated(*index, item, *run)?;
      }
      Event::ProjectCreated { id, name, root } => self.create_project(
        *id,
        Project {
          name: name.clone(),
          root: root.clone(),
          scratch: false,
        },
      )?,
      Event::ProjectRemoved { id } => self.project_removed(*id)?,
      Event::PromptSuggested { prompt, run } => {
        self.prompt_suggested(prompt, *run)?;
      }
      Event::PullRequestChanged { status, thread } => {
        self
          .thread_mut(*thread)?
          .pull_request
          .as_mut()
          .context(state_error::PullRequestNotFound { id: *thread })?
          .status = Some(*status);
      }
      Event::PullRequestOpened {
        pull_request,
        thread,
      } => {
        self.thread_mut(*thread)?.pull_request = Some(pull_request.clone());
      }
      Event::QueuePaused { thread } => self.queue_paused(*thread)?,
      Event::QueueResumed { thread } => {
        self.open(*thread)?.queue = QueueState::Flowing;
      }
      Event::QueueResuming { at, thread } => {
        self.queue_resuming(*at, *thread)?;
      }
      Event::RunCancelled { id } => {
        self.queued_run(*id)?.state = RunState::Cancelled;
      }
      Event::RunCheckpointed { checkpoint, id } => {
        self.queued_run(*id)?.checkpoint = Some(checkpoint.clone());
      }
      Event::RunCompleted {
        id,
        stop_reason,
        transcript,
      } => self.run_completed(*id, *stop_reason, transcript)?,
      Event::RunDiffed {
        checkpoint,
        files,
        id,
      } => self.run_diffed(checkpoint, files, *id)?,
      Event::RunEdited {
        attachments,
        id,
        prompt,
      } => {
        let run = self.queued_run(*id)?;
        run.attachments.clone_from(attachments);
        run.prompt.clone_from(prompt);
      }
      Event::RunFailed {
        id,
        message,
        transcript,
      } => self.run_failed(
        *id,
        RunState::Failed {
          message: message.clone(),
        },
        message,
        transcript,
      )?,
      Event::RunLimited {
        id,
        message,
        resets,
        transcript,
      } => self.run_failed(
        *id,
        RunState::Limited {
          message: message.clone(),
          resets: *resets,
        },
        message,
        transcript,
      )?,
      Event::RunMoved { before, id } => self.run_moved(*before, *id)?,
      Event::RunQueued {
        attachments,
        fresh,
        id,
        origin,
        prompt,
        steer,
        thread,
      } => self.run_queued(
        *id,
        Run {
          attachments: attachments.clone(),
          fresh: *fresh,
          origin: *origin,
          steer: *steer,
          ..Run::queued(*thread, prompt.clone())
        },
      )?,
      Event::RunStarted {
        id,
        prompt,
        session,
      } => self.run_started(*id, prompt, *session)?,
      Event::RunSteered { id } => self.run_steered(*id)?,
      Event::ScratchCreated { id, root } => self.scratch_created(*id, root)?,
      Event::SessionCommands { commands, id } => {
        self.running_session(*id)?.commands.clone_from(commands);
      }
      Event::SessionConfigured { id, options } => {
        self.running_session(*id)?.options.clone_from(options);
      }
      Event::SessionEnded { id } => self.session_ended(*id)?,
      Event::SessionJobs { id, jobs } => {
        self.running_session(*id)?.jobs.clone_from(jobs);
      }
      Event::SessionStarted {
        capabilities,
        harness,
        id,
        native,
        since,
        thread,
      } => self.session_started(
        capabilities,
        harness,
        *id,
        native.as_deref(),
        *since,
        *thread,
      )?,
      Event::SettingChanged { key, scope, value } => {
        self.setting_changed(key, *scope, value.as_ref())?;
      }
      Event::SideChatStarted { id } => self.side_chat_started(*id)?,
      Event::StepsSummarized {
        first,
        run,
        summary,
      } => self.steps_summarized(*first, *run, summary)?,
      Event::TaskAcknowledged { id } => {
        if let TaskState::Ended { delivery, .. } =
          &mut self.task_mut(*id)?.state
        {
          *delivery = Delivery::Acknowledged;
        }
      }
      Event::TaskCreated {
        child,
        id,
        parent,
        parent_run,
        run,
        title,
      } => self.task_created(*child, *id, *parent, *parent_run, *run, title)?,
      Event::TaskEnded { id, state, wake } => {
        self.task_ended(*id, state, *wake)?;
      }
      Event::ThreadArchived { id } => self.thread_archived(*id)?,
      Event::ThreadClosed { id } => self.thread_closed(*id)?,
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
        self
          .thread_created(*id, *parent, *pending, *project, title, worktree)?;
      }
      Event::ThreadDeleted { id } => self.thread_deleted(*id)?,
      Event::ThreadForked { id, maker, run } => {
        self.thread_forked(*id, *maker, *run)?;
      }
      Event::ThreadPinned { id } => self.thread_pinned(*id)?,
      Event::ThreadRenamed { id, title } => self.thread_renamed(*id, title)?,
      Event::ThreadReopened { id } => self.thread_reopened(*id)?,
      Event::ThreadRewound { run, thread } => {
        self.thread_rewound(*run, *thread)?;
      }
      Event::ThreadSnoozed { id, until } => {
        self.open(*id)?.snoozed = Some(*until);
      }
      Event::ThreadTitled { id, title } => self.thread_titled(*id, title)?,
      Event::ThreadUnarchived { id } => self.thread_unarchived(*id)?,
      Event::ThreadUnpinned { id } => self.thread_unpinned(*id)?,
      Event::ThreadUnread { id } => self.thread_unread(*id)?,
      Event::ThreadViewed { run, thread } => {
        self.thread_viewed(*run, *thread)?;
      }
      Event::ThreadWoke { id } => self.thread_woke(*id)?,
      Event::QuotaUpdated { at, quota, session } => {
        self.quota_updated(*at, quota, *session)?;
      }
      Event::UpstreamChanged { thread, upstream } => {
        self.open_thread(*thread)?.upstream = *upstream;
      }
      Event::UsageRecorded { at, run, usage } => {
        self.usage_recorded(*at, *run, usage)?;
      }
      Event::WorktreeAdded {
        base,
        branch,
        remote,
        thread,
      } => {
        let named = self.naming(*thread, branch.as_deref());
        let thread = self.adding_worktree(*thread)?;
        thread.base.clone_from(base);
        thread.branch.clone_from(branch);
        thread.named = named;
        thread.remote.clone_from(remote);
        thread.request = WorktreeRequest {
          base: base.clone(),
          ..WorktreeRequest::default()
        };
        thread.setup.finish(StageStatus::Done);
        thread.worktree_state = WorktreeState::Ready;
      }
      Event::WorktreeCancelled { thread } => {
        self.worktree_cancelled(*thread)?;
      }
      Event::WorktreeCleaned { cleanup, entry } => {
        self.worktree_cleaned(*cleanup, entry)?;
      }
      Event::WorktreeBranched {
        branch,
        remote,
        thread,
      } => {
        let named = self.naming(*thread, branch.as_deref());
        let thread = self.open_thread(*thread)?;
        thread.branch.clone_from(branch);
        thread.named = named;
        thread.remote.clone_from(remote);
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
      } => self.worktree_commit_failed(commit.as_deref(), message, *thread)?,
      Event::WorktreeCommitPhase { phase, thread } => {
        self.worktree_commit_phase(*phase, *thread)?;
      }
      Event::WorktreeCommitted {
        commit,
        pushed,
        thread,
      } => self.worktree_committed(commit, *pushed, *thread)?,
      Event::WorktreeCommitting { thread, .. }
      | Event::WorktreeSyncing { thread, .. } => {
        self.worktree_committing(*thread)?;
      }
      Event::WorktreeFailed { message, thread } => {
        let thread = self.adding_worktree(*thread)?;
        thread.setup.finish(StageStatus::Failed);
        thread.worktree_state = WorktreeState::Failed {
          message: message.clone(),
        };
      }
      Event::WorktreePlanned { commands, thread } => {
        self.adding_worktree(*thread)?.setup.plan(commands);
      }
      Event::WorktreeProgressed { stage, thread } => {
        let thread = self.adding_worktree(*thread)?;
        thread.setup.begin((*stage).into());
        thread.worktree_state = WorktreeState::Adding;
      }
      Event::WorktreeRequested { request, thread } => {
        self.worktree_requested(request, *thread)?;
      }
      Event::WorktreeRetried { thread } => self.worktree_retried(*thread)?,
      Event::WorktreeSetup { command, thread } => {
        let thread = self.adding_worktree(*thread)?;
        thread.setup.begin(StageKind::Command {
          command: command.clone(),
        });
        thread.worktree_state = WorktreeState::Setup;
      }
      Event::WorktreeSynced {
        commit,
        pushed,
        thread,
      } => {
        self.committing(*thread)?.commit = Some(CommitState::Committed {
          commit: commit.clone(),
          pushed: *pushed,
        });
      }
    }

    Ok(())
  }

  pub fn apply_at(
    &mut self,
    event: &Event,
    at: Option<Timestamp>,
  ) -> Result<(), StateError> {
    let ended = match event {
      Event::SessionEnded { id } => self.session_run(*id).map(|(id, _)| id),
      _ => event.ends_run(),
    };

    self.apply(event)?;

    if let Some(run) = ended.and_then(|id| self.runs.get_mut(id)) {
      run.ended = at;
    }

    if let Event::RunStarted { id, .. } = event
      && let Some(run) = self.runs.get_mut(*id)
    {
      run.started = at;
    }

    if let Event::SessionEnded { id } = event
      && let Some(session) = self.sessions.get_mut(id)
    {
      session.state = SessionState::Ended { at };
    }

    if let Event::WorktreeAdded { thread, .. }
    | Event::WorktreeCancelled { thread }
    | Event::WorktreeFailed { thread, .. }
    | Event::WorktreePlanned { thread, .. }
    | Event::WorktreeProgressed { thread, .. }
    | Event::WorktreeSetup { thread, .. } = event
      && let Some(thread) = self.threads.get_mut(thread)
    {
      thread.setup.stamp(at);
    }

    Ok(())
  }

  fn approval_expired(
    &mut self,
    id: ApprovalId,
    reason: &str,
  ) -> Result<(), StateError> {
    self.pending_approval(id)?;

    self.approvals.settle(
      id,
      ApprovalState::Expired {
        reason: reason.into(),
      },
    );

    Ok(())
  }

  fn approval_requested(
    &mut self,
    detail: &ToolDetail,
    id: ApprovalId,
    input: bool,
    options: &[ApprovalOption],
    session: SessionId,
    title: &str,
  ) -> Result<(), StateError> {
    ensure! {
      !self.approvals().contains_key(&id),
      state_error::ApprovalExists { id },
    }

    let thread = self.running_session(session)?.thread;

    if let ThreadState::Open(open) = &mut self.thread_mut(thread)?.state {
      open.snoozed = None;
    }

    let (run, index) =
      self.session_run(session).map_or((None, 0), |(id, run)| {
        (Some(id), run.transcript.items().len())
      });

    self.approvals.insert(
      id,
      Approval {
        detail: detail.clone(),
        index,
        input,
        options: options.to_vec(),
        run,
        session,
        state: ApprovalState::Pending,
        title: title.into(),
      },
    );

    Ok(())
  }

  fn approval_resolved(
    &mut self,
    id: ApprovalId,
    response: &ApprovalResponse,
  ) -> Result<(), StateError> {
    let approval = self.pending_approval(id)?;

    match response {
      ApprovalResponse::Answered { .. } => ensure! {
        approval.input,
        state_error::ApprovalInput { id },
      },
      ApprovalResponse::Declined => {}
      ApprovalResponse::Selected { option } => ensure! {
        approval.options.iter().any(|candidate| candidate.id == *option),
        state_error::ApprovalOptionNotFound { id, option },
      },
    }

    self.approvals.settle(
      id,
      ApprovalState::Resolved {
        response: response.clone(),
      },
    );

    Ok(())
  }

  pub fn approvals(&self) -> &BTreeMap<ApprovalId, Approval> {
    self.approvals.all()
  }

  pub fn automation(
    &self,
    id: AutomationId,
  ) -> Result<&Automation, StateError> {
    self
      .automations
      .get(&id)
      .context(state_error::AutomationNotFound { id })
  }

  fn automation_created(
    &mut self,
    id: AutomationId,
    next: Option<Timestamp>,
    spec: &AutomationSpec,
    thread: Option<ThreadId>,
  ) -> Result<(), StateError> {
    ensure! {
      !self.automations.contains_key(&id),
      state_error::AutomationExists { id },
    }

    self.check_automation(id, spec)?;

    if let Some(thread) = thread {
      self.check_automation_thread(spec.project, thread)?;
    }

    self.automations.insert(
      id,
      Automation {
        runs: Vec::new(),
        skipped: None,
        spec: spec.clone(),
        state: AutomationState::Active { next },
        thread,
      },
    );

    Ok(())
  }

  fn automation_mut(
    &mut self,
    id: AutomationId,
  ) -> Result<&mut Automation, StateError> {
    self
      .automations
      .get_mut(&id)
      .context(state_error::AutomationNotFound { id })
  }

  fn automation_paused(&mut self, id: AutomationId) -> Result<(), StateError> {
    let automation = self.automation_mut(id)?;

    ensure! {
      !automation.paused(),
      state_error::AutomationPaused { id },
    }

    automation.state = AutomationState::Paused;

    Ok(())
  }

  fn automation_resumed(
    &mut self,
    id: AutomationId,
    next: Option<Timestamp>,
  ) -> Result<(), StateError> {
    let automation = self.automation_mut(id)?;

    ensure! {
      automation.paused(),
      state_error::AutomationNotPaused { id },
    }

    automation.state = AutomationState::Active { next };

    Ok(())
  }

  fn automation_skipped(
    &mut self,
    id: AutomationId,
    next: Option<Timestamp>,
    reason: &str,
  ) -> Result<(), StateError> {
    let automation = self.automation_mut(id)?;

    automation.reschedule(next);

    automation.skipped = Some(reason.into());

    Ok(())
  }

  fn automation_threaded(
    &mut self,
    id: AutomationId,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    let project = self.automation(id)?.spec.project;

    self.check_automation_thread(project, thread)?;

    self.automation_mut(id)?.thread = Some(thread);

    Ok(())
  }

  fn automation_triggered(
    &mut self,
    id: AutomationId,
    next: Option<Timestamp>,
    run: RunId,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    self.thread_run(thread, run)?;

    let automation = self.automation_mut(id)?;

    automation.reschedule(next);

    automation.runs.push(run);

    automation.skipped = None;

    Ok(())
  }

  fn automation_updated(
    &mut self,
    id: AutomationId,
    next: Option<Timestamp>,
    spec: &AutomationSpec,
  ) -> Result<(), StateError> {
    self.automation(id)?;

    self.check_automation(id, spec)?;

    let automation = self.automation_mut(id)?;

    automation.reschedule(next);

    automation.spec = spec.clone();

    Ok(())
  }

  pub fn automations(&self) -> &BTreeMap<AutomationId, Automation> {
    &self.automations
  }

  pub fn automations_of(
    &self,
    project: ProjectId,
  ) -> impl Iterator<Item = (AutomationId, &Automation)> {
    self
      .automations
      .iter()
      .filter(move |(_, automation)| automation.spec.project == project)
      .map(|(id, automation)| (*id, automation))
  }

  #[must_use]
  pub fn branch_taken(&self, branch: &str) -> bool {
    self.threads.values().any(|thread| {
      [&thread.branch, &thread.named]
        .into_iter()
        .flatten()
        .any(|taken| taken.eq_ignore_ascii_case(branch))
    })
  }

  pub fn check(&self) -> Result<(), StateError> {
    for (id, approval) in self.pending_approvals() {
      ensure! {
        self.session_run(approval.session).is_some(),
        state_error::ApprovalOrphaned { id },
      }
    }

    let mut threads = BTreeSet::new();

    for (id, run) in self.runs.all() {
      ensure! {
        run.state != RunState::Running || threads.insert(run.thread),
        state_error::ThreadBusy { id: run.thread },
      }

      ensure! {
        run.state == RunState::Running || run.transcript.settled(),
        state_error::RunUnsettled { id: *id },
      }
    }

    for (id, thread) in &self.threads {
      ensure! {
        thread.resuming().is_none() || self.limit(*id).is_some(),
        state_error::ThreadNotLimited { id: *id },
      }
    }

    let mut threads = BTreeSet::new();

    for session in self.sessions.values() {
      ensure! {
        session.state != SessionState::Running
          || threads.insert(session.thread),
        state_error::ThreadSessions { id: session.thread },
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

    self.project(spec.project)?;

    Ok(())
  }

  fn check_automation_thread(
    &self,
    project: ProjectId,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    let candidate = self.thread(thread)?;

    ensure! {
      candidate.is_open(),
      state_error::ThreadClosed { id: thread },
    }

    ensure! {
      candidate.project == project,
      state_error::ThreadProject { project, thread },
    }

    Ok(())
  }

  #[must_use]
  pub fn cleanup(&self) -> Option<&Cleanup> {
    self.cleanup.as_ref()
  }

  fn cleanup_started(
    &mut self,
    entries: &[CleanupEntry],
    id: CleanupId,
    threads: &[ThreadId],
  ) -> Result<(), StateError> {
    if let Some(running) =
      self.cleanup.as_ref().filter(|cleanup| !cleanup.done())
    {
      return state_error::CleanupRunning { id: running.id }.fail();
    }

    self.cleanup = Some(Cleanup {
      entries: entries.to_vec(),
      id,
      pending: threads.iter().copied().collect(),
    });

    Ok(())
  }

  fn clone_finished(
    &mut self,
    id: CloneId,
    project: ProjectId,
  ) -> Result<(), StateError> {
    self.cloning(id)?;

    self.project(project)?;

    self.clones.remove(&id);

    Ok(())
  }

  fn clone_started(
    &mut self,
    id: CloneId,
    root: &Utf8Path,
    url: &CloneUrl,
  ) -> Result<(), StateError> {
    ensure! {
      !self.clones.contains_key(&id),
      state_error::CloneExists { id },
    }

    ensure! {
      !self.projects.values().any(|project| project.root == root),
      state_error::ProjectRootExists { root },
    }

    ensure! {
      !self
        .clones
        .values()
        .any(|clone| clone.cloning() && clone.root == root),
      state_error::CloneRootTaken { root },
    }

    self.clones.insert(
      id,
      ProjectClone {
        root: root.into(),
        state: CloneState::Cloning {
          percent: None,
          stage: CloneStage::Connecting,
        },
        url: url.clone(),
      },
    );

    Ok(())
  }

  #[must_use]
  pub fn clones(&self) -> &BTreeMap<CloneId, ProjectClone> {
    &self.clones
  }

  fn cloning(&mut self, id: CloneId) -> Result<&mut ProjectClone, StateError> {
    let clone = self
      .clones
      .get_mut(&id)
      .context(state_error::CloneNotFound { id })?;

    ensure!(clone.cloning(), state_error::CloneNotRunning { id });

    Ok(clone)
  }

  pub fn committable(&self, id: ThreadId) -> Result<(), StateError> {
    self.usable(id)?;

    ensure! {
      !self.thread(id)?.commit.as_ref().is_some_and(CommitState::pending),
      state_error::CommitPending { id },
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
    let thread = self.thread_mut(id)?;

    ensure! {
      thread.commit.as_ref().is_some_and(CommitState::pending),
      state_error::CommitNotPending { id },
    }

    Ok(thread)
  }

  #[must_use]
  pub fn context(&self, thread: ThreadId) -> Option<ContextWindow> {
    self.contexts.get(&thread).copied()
  }

  pub fn conversation(&self, thread: ThreadId) -> Vec<(RunId, &Run)> {
    self
      .threads
      .get(&thread)
      .and_then(|thread| thread.fork.as_ref())
      .into_iter()
      .flat_map(|fork| &fork.runs)
      .filter_map(|id| Some((*id, self.runs().get(id)?)))
      .chain(self.runs_of(thread).filter(|(_, run)| !run.rewound))
      .collect()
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

  pub fn decide(&self, command: &Command) -> Result<Option<Event>, StateError> {
    Ok(Some(match *command {
      Command::ArchiveThread { archived, thread } => {
        if archived {
          Event::ThreadArchived { id: thread }
        } else {
          Event::ThreadUnarchived { id: thread }
        }
      }
      Command::CancelClone { clone } => Event::CloneCancelled { id: clone },
      Command::CancelWorktree { thread } => Event::WorktreeCancelled { thread },
      Command::Configure {
        ref option,
        thread,
        ref value,
      } => Event::ThreadConfigured {
        id: thread,
        option: option.clone(),
        value: value.clone(),
      },
      Command::DeleteAutomation { automation } => {
        Event::AutomationDeleted { id: automation }
      }
      Command::MarkUnread { thread } => {
        if self.thread(thread)?.viewed.is_none() {
          return Ok(None);
        }

        Event::ThreadUnread { id: thread }
      }
      Command::MoveRun { before, run } => {
        self.unsteered(run)?;

        Event::RunMoved { before, id: run }
      }
      Command::PinThread { pinned, thread } => {
        if pinned {
          Event::ThreadPinned { id: thread }
        } else {
          Event::ThreadUnpinned { id: thread }
        }
      }
      Command::RenameThread { thread, ref title } => Event::ThreadRenamed {
        id: thread,
        title: title.trim().into(),
      },
      Command::SnoozeThread { thread, until } => match until {
        Some(until) => Event::ThreadSnoozed { id: thread, until },
        None => Event::ThreadWoke { id: thread },
      },
      Command::ViewThread { run, thread } => {
        if self.thread(thread)?.viewed == Some(run) {
          return Ok(None);
        }

        Event::ThreadViewed { run, thread }
      }
      Command::Branches { .. }
      | Command::Cancel { .. }
      | Command::Cleanup
      | Command::CloneProject { .. }
      | Command::CloseThread { .. }
      | Command::Commit { .. }
      | Command::ConfigureSettings { .. }
      | Command::CreateAutomation { .. }
      | Command::CreateBranch { .. }
      | Command::CreateProject { .. }
      | Command::CreateThread { .. }
      | Command::Delegate { .. }
      | Command::DeleteThread { .. }
      | Command::Diff { .. }
      | Command::EditRun { .. }
      | Command::EndSession { .. }
      | Command::Files { .. }
      | Command::ForkThread { .. }
      | Command::Harnesses
      | Command::Machine
      | Command::Message { .. }
      | Command::OpenAutomation { .. }
      | Command::OpenProject { .. }
      | Command::OpenScratch
      | Command::PauseAutomation { .. }
      | Command::Probe { .. }
      | Command::Pull { .. }
      | Command::Push { .. }
      | Command::ReadFile { .. }
      | Command::Refresh { .. }
      | Command::RemoveProject { .. }
      | Command::ReopenThread { .. }
      | Command::Resolve { .. }
      | Command::Resume { .. }
      | Command::ResumeLimited { .. }
      | Command::Rewind { .. }
      | Command::RunAutomation { .. }
      | Command::Send { .. }
      | Command::SignIn { .. }
      | Command::StartSideChat { .. }
      | Command::SteerRun { .. }
      | Command::Stop { .. }
      | Command::SwitchBranch { .. }
      | Command::UpdateAutomation { .. } => {
        return state_error::CommandUndecided.fail();
      }
    }))
  }

  fn end_run(&mut self, id: RunId, state: RunState, reason: &str) {
    if let Some(run) = self.runs.get_mut(id) {
      run.state = state;

      run.transcript.settle();
    }

    self
      .approvals
      .expire(reason, |approval| approval.run == Some(id));
  }

  #[must_use]
  pub fn forkable(&self, thread: ThreadId) -> Option<RunId> {
    self
      .runs_of(thread)
      .rfind(|(_, run)| !run.rewound && !run.state.is_active())
      .map(|(id, _)| id)
  }

  pub fn harnesses(&self) -> &BTreeMap<HarnessName, Probe> {
    &self.harnesses
  }

  #[must_use]
  pub fn home(&self, automation: &Automation) -> Option<ThreadId> {
    automation.thread.filter(|thread| {
      self.threads.get(thread).is_some_and(|thread| {
        thread.is_open() && thread.project == automation.spec.project
      })
    })
  }

  fn idle_session(
    &mut self,
    id: SessionId,
  ) -> Result<&mut Session, StateError> {
    ensure! {
      self.session_run(id).is_none(),
      state_error::SessionBusy { id },
    }

    self.running_session(id)
  }

  fn idle_thread(&self, id: ThreadId) -> Result<(), StateError> {
    self.thread(id)?;

    ensure! {
      !self.active(id),
      state_error::ThreadRunning { id },
    }

    Ok(())
  }

  #[must_use]
  pub fn in_checkout(&self, thread: ThreadId) -> bool {
    self.threads.get(&thread).is_some_and(|thread| {
      self
        .projects
        .values()
        .any(|project| project.root == thread.worktree)
    })
  }

  fn inherit(&mut self, id: ThreadId, fork: Fork) -> Result<(), StateError> {
    ensure! {
      self.open_thread(id)?.fork.is_none()
        && self.runs_of(id).next().is_none(),
      state_error::ThreadNotEmpty { id },
    }

    let Thread {
      config, harness, ..
    } = self.threads[&fork.thread].clone();

    let thread = self.thread_mut(id)?;

    thread.config = config;

    thread.fork = Some(fork);

    thread.harness = harness;

    Ok(())
  }

  fn item_updated(
    &mut self,
    index: usize,
    item: &Item,
    run: RunId,
  ) -> Result<(), StateError> {
    ensure! {
      self.running_run(run)?.transcript.set(index, item.clone()),
      state_error::ItemIndex { index, run },
    }

    Ok(())
  }

  #[must_use]
  pub fn jobs(&self, thread: ThreadId) -> Option<(SessionId, &[Job])> {
    self
      .sessions
      .iter()
      .find(|(_, session)| session.thread == thread && !session.jobs.is_empty())
      .map(|(id, session)| (*id, session.jobs.as_slice()))
  }

  #[must_use]
  pub fn last_run(&self, thread: ThreadId) -> Option<(RunId, &Run)> {
    self.runs_of(thread).rfind(|(_, run)| !run.rewound)
  }

  #[must_use]
  pub fn limit(&self, thread: ThreadId) -> Option<(RunId, UsageLimit)> {
    let queue = self.threads.get(&thread)?.queue();

    if queue == QueueState::Flowing && !self.queue(thread).is_empty() {
      return None;
    }

    let (id, run) = self.runs_of(thread).rfind(|(_, run)| {
      !run.rewound
        && !matches!(run.state, RunState::Cancelled | RunState::Queued)
    })?;

    let RunState::Limited { resets, .. } = run.state else {
      return None;
    };

    let limit = match (queue, resets) {
      (QueueState::Resuming { at }, _) => UsageLimit::Resuming { at },
      (QueueState::Flowing | QueueState::Paused, Some(at)) => {
        UsageLimit::Resets { at }
      }
      (QueueState::Flowing | QueueState::Paused, None) => UsageLimit::Unknown,
    };

    Some((id, limit))
  }

  pub fn live_sessions(
    &self,
    thread: ThreadId,
  ) -> impl Iterator<Item = (SessionId, &Session)> {
    self
      .sessions
      .iter()
      .filter(move |(_, session)| {
        session.thread == thread && session.state == SessionState::Running
      })
      .map(|(id, session)| (*id, session))
  }

  fn naming(&self, id: ThreadId, branch: Option<&str>) -> Option<String> {
    let thread = self.threads.get(&id)?;

    let own = !self.in_checkout(id)
      && !self.threads.iter().any(|(other, sharing)| {
        *other != id && sharing.worktree == thread.worktree
      });

    let adding = thread.worktree_state.pending()
      || thread.worktree_state == WorktreeState::Removed;

    let made = own && adding && thread.branch.is_none();

    thread
      .named
      .clone()
      .or_else(|| branch.filter(|_| made).map(str::to_owned))
  }

  fn open(&mut self, id: ThreadId) -> Result<&mut Open, StateError> {
    match &mut self.thread_mut(id)?.state {
      ThreadState::Closed => state_error::ThreadClosed { id }.fail(),
      ThreadState::Open(open) => Ok(open),
    }
  }

  fn open_thread(&mut self, id: ThreadId) -> Result<&mut Thread, StateError> {
    let thread = self.thread_mut(id)?;

    ensure! {
      thread.is_open(),
      state_error::ThreadClosed { id },
    }

    Ok(thread)
  }

  fn opened(&mut self, id: RunId) {
    if let Some(run) = self.runs().get(&id)
      && run.fresh
      && run.state == RunState::Queued
    {
      let thread = run.thread;

      self.contexts.remove(&thread);
    }
  }

  pub fn pending(
    &self,
    thread: ThreadId,
  ) -> impl Iterator<Item = (ApprovalId, &Approval)> {
    self.pending_approvals().filter(move |(_, approval)| {
      self
        .sessions
        .get(&approval.session)
        .is_some_and(|session| session.thread == thread)
    })
  }

  fn pending_approval(&self, id: ApprovalId) -> Result<&Approval, StateError> {
    let approval = self
      .approvals()
      .get(&id)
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
  ) -> impl Iterator<Item = (ApprovalId, &Approval)> {
    self.approvals.pending()
  }

  #[must_use]
  pub fn progress(&self, thread: ThreadId) -> Progress {
    if self.pending(thread).next().is_some() {
      return Progress::Waiting;
    }

    match self
      .threads
      .get(&thread)
      .map(|thread| &thread.worktree_state)
    {
      Some(WorktreeState::Cancelled) => return Progress::Stopped,
      Some(WorktreeState::Failed { .. }) => return Progress::Failed,
      Some(
        WorktreeState::Adding
        | WorktreeState::Ready
        | WorktreeState::Removed
        | WorktreeState::Setup,
      )
      | None => {}
    }

    if self.limit(thread).is_some() {
      return Progress::Limited;
    }

    let Some((_, last)) = self.last_run(thread) else {
      return Progress::Idle;
    };

    match last.state {
      RunState::Cancelled
      | RunState::Completed {
        stop_reason: StopReason::Cancelled,
      } => Progress::Stopped,
      RunState::Completed { .. } => Progress::Done,
      RunState::Failed { .. } => Progress::Failed,
      RunState::Limited { .. } => Progress::Limited,
      RunState::Queued
        if self.threads.get(&thread).is_some_and(Thread::paused) =>
      {
        Progress::Paused
      }
      RunState::Queued | RunState::Running => Progress::Working,
    }
  }

  pub fn project(&self, id: ProjectId) -> Result<&Project, StateError> {
    self
      .projects
      .get(&id)
      .context(state_error::ProjectNotFound { id })
  }

  fn project_removed(&mut self, id: ProjectId) -> Result<(), StateError> {
    self.project(id)?;

    ensure! {
      self.threads_of(id).next().is_none()
        && self.automations_of(id).next().is_none(),
      state_error::ProjectNotEmpty { id },
    }

    self.projects.remove(&id);

    self.settings.remove(Scope::Project(id));

    Ok(())
  }

  pub fn projects(&self) -> &BTreeMap<ProjectId, Project> {
    &self.projects
  }

  fn prompt_suggested(
    &mut self,
    prompt: &str,
    id: RunId,
  ) -> Result<(), StateError> {
    self.run(id)?;

    ensure! {
      self.suggestible(id),
      state_error::SuggestionRefused { run: id },
    }

    ensure! {
      !prompt.trim().is_empty()
        && prompt.chars().count() <= Run::SUGGESTION_LEN,
      state_error::SuggestionLength {
        max: Run::SUGGESTION_LEN,
        run: id,
      },
    }

    self.run_mut(id)?.suggestion = Some(prompt.into());

    Ok(())
  }

  pub fn pull_clear(&self, id: ThreadId) -> Result<(), StateError> {
    ensure! {
      !self.active(id) && !self.worktree_busy(id),
      state_error::PullRunning { id },
    }

    Ok(())
  }

  pub fn pullable(&self, id: ThreadId) -> Result<(), StateError> {
    self.pull_clear(id)?;

    self.committable(id)
  }

  #[must_use]
  pub fn queue(&self, thread: ThreadId) -> Vec<(RunId, &Run)> {
    let mut queue = self
      .runs_of(thread)
      .filter(|(_, run)| run.state == RunState::Queued)
      .collect::<Vec<(RunId, &Run)>>();

    queue.sort_by_key(|(_, run)| !run.steer);

    queue
  }

  fn queue_paused(&mut self, id: ThreadId) -> Result<(), StateError> {
    let open = self.open(id)?;

    ensure! {
      open.queue != QueueState::Paused,
      state_error::QueuePaused { id },
    }

    open.queue = QueueState::Paused;

    Ok(())
  }

  fn queue_resuming(
    &mut self,
    at: Timestamp,
    id: ThreadId,
  ) -> Result<(), StateError> {
    self.open_thread(id)?;

    ensure! {
      matches!(
        self.limit(id),
        Some((_, UsageLimit::Resets { .. } | UsageLimit::Resuming { .. })),
      ),
      state_error::ThreadNotLimited { id },
    }

    self.open(id)?.queue = QueueState::Resuming { at };

    Ok(())
  }

  fn queued_run(&mut self, id: RunId) -> Result<&mut Run, StateError> {
    let run = self.run_mut(id)?;

    ensure! {
      run.state == RunState::Queued,
      state_error::RunNotQueued { id },
    }

    Ok(run)
  }

  fn quota_updated(
    &mut self,
    at: Timestamp,
    quota: &Quota,
    session: SessionId,
  ) -> Result<(), StateError> {
    let harness = self
      .sessions
      .get(&session)
      .context(state_error::SessionNotFound { id: session })?
      .harness
      .clone();

    self.quotas.insert(
      harness,
      QuotaEntry {
        at,
        quota: quota.clone(),
      },
    );

    Ok(())
  }

  pub fn quotas(&self) -> &BTreeMap<HarnessName, QuotaEntry> {
    &self.quotas
  }

  pub fn revertible(&self, id: RunId) -> Result<&str, StateError> {
    let run = self.run(id)?;

    let thread = run.thread;

    ensure! {
      !self.in_checkout(thread),
      state_error::WorktreeCheckout {
        path: &self.thread(thread)?.worktree,
      },
    }

    self.unshared(thread)?;

    ensure! {
      !self.side_chat_conflict(thread),
      state_error::WorktreeSideChat { id: thread },
    }

    run
      .checkpoint
      .as_deref()
      .context(state_error::RunNoCheckpoint { id })
  }

  pub fn rewindable(&self, id: RunId) -> Result<(), StateError> {
    let run = self.run(id)?;

    ensure!(!run.rewound, state_error::RunRewound { id });

    ensure! {
      self.thread(run.thread)?.is_open(),
      state_error::ThreadClosed { id: run.thread },
    }

    self.idle_thread(run.thread)
  }

  pub fn run(&self, id: RunId) -> Result<&Run, StateError> {
    self
      .runs()
      .get(&id)
      .context(state_error::RunNotFound { id })
  }

  fn run_completed(
    &mut self,
    id: RunId,
    stop_reason: StopReason,
    transcript: &Transcript,
  ) -> Result<(), StateError> {
    let thread = self.running_run(id)?.thread;

    let steered = if stop_reason == StopReason::Cancelled
      && self.thread(thread)?.queue() == QueueState::Flowing
    {
      self
        .queue(thread)
        .into_iter()
        .find_map(|(id, run)| run.steer.then_some(id))
    } else {
      None
    };

    let run = self.running_run(id)?;

    if !transcript.is_empty() {
      run.transcript.clone_from(transcript);
    }

    run.steered = steered;

    self.end_run(id, RunState::Completed { stop_reason }, "turn ended");

    Ok(())
  }

  fn run_diffed(
    &mut self,
    checkpoint: &str,
    files: &[FileChange],
    id: RunId,
  ) -> Result<(), StateError> {
    let run = self.running_run(id)?;

    ensure! {
      run.checkpoint.is_some(),
      state_error::RunNoCheckpoint { id },
    }

    ensure! {
      run.end.is_none(),
      state_error::RunDiffed { id },
    }

    run.end = Some(checkpoint.into());

    files.clone_into(&mut run.changes);

    Ok(())
  }

  fn run_failed(
    &mut self,
    id: RunId,
    state: RunState,
    reason: &str,
    transcript: &Transcript,
  ) -> Result<(), StateError> {
    let run = self.run_mut(id)?;

    ensure! {
      run.state.is_active(),
      state_error::RunFinished { id },
    }

    if !transcript.is_empty() {
      run.transcript.clone_from(transcript);
    }

    self.opened(id);

    self.end_run(id, state, reason);

    Ok(())
  }

  fn run_moved(
    &mut self,
    before: Option<RunId>,
    id: RunId,
  ) -> Result<(), StateError> {
    let run = self.queued_run(id)?;

    let (steer, thread) = (run.steer, run.thread);

    if let Some(before) = before {
      let other = self.queued_run(before)?;

      ensure! {
        before != id && other.steer == steer && other.thread == thread,
        state_error::RunMove { before, id },
      }
    }

    self.runs.place(thread, id, before);

    Ok(())
  }

  fn run_mut(&mut self, id: RunId) -> Result<&mut Run, StateError> {
    self
      .runs
      .get_mut(id)
      .context(state_error::RunNotFound { id })
  }

  fn run_queued(&mut self, id: RunId, run: Run) -> Result<(), StateError> {
    ensure! {
      !self.runs().contains_key(&id),
      state_error::RunExists { id },
    }

    self.open(run.thread)?.returned = false;

    self.runs.insert(id, run);

    Ok(())
  }

  fn run_started(
    &mut self,
    id: RunId,
    prompt: &str,
    session: SessionId,
  ) -> Result<(), StateError> {
    let thread = self.idle_session(session)?.thread;

    match self.runs().get(&id) {
      Some(run) => {
        ensure! {
          run.state == RunState::Queued,
          state_error::RunExists { id },
        }

        ensure! {
          run.thread == thread,
          state_error::SessionThread {
            session,
            thread: run.thread,
          },
        }
      }
      None => {
        self.runs.insert(id, Run::queued(thread, prompt.into()));
      }
    }

    self.opened(id);

    self.runs.start(thread, id);

    let run = self.runs.get_mut(id).unwrap();

    run.session = Some(session);

    run.state = RunState::Running;

    Ok(())
  }

  fn run_steered(&mut self, id: RunId) -> Result<(), StateError> {
    let run = self.queued_run(id)?;

    ensure!(!run.fresh, state_error::RunFresh { id });

    ensure!(!run.steer, state_error::RunSteers { id });

    run.steer = true;

    let thread = run.thread;

    self.runs.place(thread, id, None);

    Ok(())
  }

  #[must_use]
  pub fn running(&self, thread: ThreadId) -> Option<(RunId, &Run)> {
    self
      .runs_of(thread)
      .find(|(_, run)| run.state == RunState::Running)
  }

  fn running_run(&mut self, id: RunId) -> Result<&mut Run, StateError> {
    let run = self.run_mut(id)?;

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
    self.runs.all()
  }

  pub fn runs_of(
    &self,
    thread: ThreadId,
  ) -> impl DoubleEndedIterator<Item = (RunId, &Run)> {
    self.runs.of(thread)
  }

  #[must_use]
  pub fn scratch(&self) -> Option<ProjectId> {
    self
      .projects
      .iter()
      .find(|(_, project)| project.scratch)
      .map(|(id, _)| *id)
  }

  fn scratch_created(
    &mut self,
    id: ProjectId,
    root: &Utf8Path,
  ) -> Result<(), StateError> {
    if let Some(existing) = self.scratch() {
      return state_error::ScratchExists { id: existing }.fail();
    }

    self.create_project(
      id,
      Project {
        name: Project::SCRATCH.into(),
        root: root.into(),
        scratch: true,
      },
    )
  }

  fn session_ended(&mut self, id: SessionId) -> Result<(), StateError> {
    self.running_session(id)?;

    if let Some((run, _)) = self.session_run(id) {
      self.end_run(
        run,
        RunState::Failed {
          message: Self::SESSION_ENDED.into(),
        },
        Self::SESSION_ENDED,
      );
    }

    self
      .approvals
      .expire(Self::SESSION_ENDED, |approval| approval.session == id);

    let session = self.running_session(id)?;

    session.jobs = Vec::new();

    session.state = SessionState::Ended { at: None };

    Ok(())
  }

  #[must_use]
  pub fn session_run(&self, session: SessionId) -> Option<(RunId, &Run)> {
    self
      .runs_of(self.sessions.get(&session)?.thread)
      .find(|(_, run)| {
        run.session == Some(session) && run.state == RunState::Running
      })
  }

  fn session_started(
    &mut self,
    capabilities: &Capabilities,
    harness: &HarnessName,
    id: SessionId,
    native: Option<&str>,
    since: Option<RunId>,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    ensure! {
      !self.sessions.contains_key(&id),
      state_error::SessionExists { id },
    }

    self
      .open_thread(thread)?
      .harness
      .get_or_insert_with(|| harness.clone());

    self.sessions.insert(
      id,
      Session {
        capabilities: capabilities.clone(),
        commands: Vec::new(),
        harness: harness.clone(),
        jobs: Vec::new(),
        native: native.map(Into::into),
        options: Vec::new(),
        since,
        state: SessionState::Running,
        thread,
      },
    );

    Ok(())
  }

  pub fn sessions(&self) -> &BTreeMap<SessionId, Session> {
    &self.sessions
  }

  fn setting_changed(
    &mut self,
    key: &SettingKey,
    scope: Scope,
    value: Option<&SettingValue>,
  ) -> Result<(), StateError> {
    if let Scope::Project(project) = scope {
      self.project(project)?;
    }

    self.settings.change(scope, key, value)?;

    Ok(())
  }

  pub fn settings(&self) -> &Settings {
    &self.settings
  }

  #[must_use]
  pub fn settles(&self, id: ThreadId, now: Timestamp) -> bool {
    let Some(thread) = self.threads.get(&id) else {
      return false;
    };

    let Some(Open {
      pinned: false,
      queue: _,
      returned: false,
      snoozed: None,
    }) = thread.open()
    else {
      return false;
    };

    let Some(days) = self.settings.settle_inactive(Some(thread.project)) else {
      return false;
    };

    let inactive = self.activity(id).is_some_and(|activity| {
      now.saturating_duration_since(activity) >= Duration::from_hours(days * 24)
    });

    if !inactive {
      return false;
    }

    let automated = self.automations.values().any(|automation| {
      automation.next().is_some() && self.home(automation) == Some(id)
    });

    let committing = thread.commit.as_ref().is_some_and(CommitState::pending);

    !thread.archived
      && !thread.worktree_state.pending()
      && !automated
      && !committing
      && self.jobs(id).is_none()
      && self.pending(id).next().is_none()
      && self.unread(id).is_none()
      && !self.working(id)
  }

  #[must_use]
  pub fn side_chat_conflict(&self, thread: ThreadId) -> bool {
    let Some(current) = self.threads.get(&thread) else {
      return false;
    };

    self.threads.iter().any(|(id, other)| {
      *id != thread
        && other.worktree == current.worktree
        && (other.side_chat() || current.side_chat())
        && self.runs_of(*id).any(|(_, run)| run.writes())
    })
  }

  fn side_chat_started(&mut self, id: ThreadId) -> Result<(), StateError> {
    let source = self
      .thread(id)?
      .parent
      .context(state_error::ThreadNoParent { id })?;

    ensure! {
      self.thread(source)?.harness.is_some(),
      state_error::ThreadNotStarted { id: source },
    }

    let runs = self
      .conversation(source)
      .into_iter()
      .filter(|(_, run)| !run.state.is_active())
      .map(|(id, _)| id)
      .collect();

    self.inherit(
      id,
      Fork {
        runs,
        side: true,
        thread: source,
      },
    )
  }

  #[must_use]
  pub fn since(&self, thread: ThreadId) -> Option<RunId> {
    self
      .conversation(thread)
      .into_iter()
      .rfind(|(_, run)| run.opens_session())
      .map(|(id, _)| id)
  }

  #[must_use]
  pub fn spent(&self, native: &str) -> Option<Cost> {
    self
      .usage
      .iter()
      .filter(|entry| {
        self
          .sessions
          .get(&entry.session)
          .is_some_and(|session| session.native.as_deref() == Some(native))
      })
      .filter_map(|entry| entry.usage.cost.clone())
      .reduce(|total, cost| Cost {
        amount: if total.currency == cost.currency {
          total.amount + cost.amount
        } else {
          cost.amount
        },
        currency: cost.currency,
      })
  }

  fn steps_summarized(
    &mut self,
    first: usize,
    id: RunId,
    summary: &str,
  ) -> Result<(), StateError> {
    let run = self.run_mut(id)?;

    ensure! {
      !summary.trim().is_empty() && summary.chars().count() <= Run::SUMMARY_LEN,
      state_error::SummaryLength {
        max: Run::SUMMARY_LEN,
        run: id,
      },
    }

    ensure! {
      run.closed().iter().any(|group| group.start == first),
      state_error::StepsOpen { first, run: id },
    }

    run.summaries.insert(first, summary.into());

    Ok(())
  }

  #[must_use]
  pub fn suggestible(&self, id: RunId) -> bool {
    let Some(run) = self.runs().get(&id) else {
      return false;
    };

    let project = self.threads.get(&run.thread).map(|thread| thread.project);

    let last = self.runs_of(run.thread).next_back().map(|(id, _)| id);

    self.settings.suggestions(project)
      && last == Some(id)
      && !run.rewound
      && run.origin.is_user()
      && run.state
        == RunState::Completed {
          stop_reason: StopReason::EndTurn,
        }
  }

  #[must_use]
  pub fn suggestion(&self, thread: ThreadId) -> Option<(RunId, &str)> {
    let (id, run) = self.runs_of(thread).next_back()?;

    let prompt = run.suggestion.as_deref()?;

    self.suggestible(id).then_some((id, prompt))
  }

  pub fn switchable(&self, id: ThreadId) -> Result<(), StateError> {
    self.usable(id)?;

    ensure! {
      !self.active(id) && !self.worktree_busy(id),
      state_error::SwitchRunning { id },
    }

    let worktree = &self.thread(id)?.worktree;

    ensure! {
      !self.threads.values().any(|thread| {
        thread.worktree == *worktree
          && thread.commit.as_ref().is_some_and(CommitState::pending)
      }),
      state_error::SwitchCommitting { id },
    }

    Ok(())
  }

  pub fn task(&self, id: TaskId) -> Result<&Task, StateError> {
    self
      .tasks
      .get(&id)
      .context(state_error::TaskNotFound { id })
  }

  fn task_created(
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
        child,
        parent,
        parent_run,
        run,
        state: TaskState::Running,
        title: title.into(),
      },
    );

    Ok(())
  }

  fn task_ended(
    &mut self,
    id: TaskId,
    outcome: &TaskOutcome,
    wake: Option<RunId>,
  ) -> Result<(), StateError> {
    let task = self.task_mut(id)?;

    ensure! {
      task.state == TaskState::Running,
      state_error::TaskFinished { id },
    }

    task.state = TaskState::Ended {
      delivery: wake
        .map_or(Delivery::Undelivered, |run| Delivery::Queued { run }),
      outcome: outcome.clone(),
    };

    Ok(())
  }

  fn task_mut(&mut self, id: TaskId) -> Result<&mut Task, StateError> {
    self
      .tasks
      .get_mut(&id)
      .context(state_error::TaskNotFound { id })
  }

  pub fn task_run(&self, task: &Task) -> Option<(RunId, &Run)> {
    self.runs_of(task.child).rfind(|(id, run)| {
      *id == task.run
        || (*id > task.run && run.steer && run.state != RunState::Cancelled)
    })
  }

  #[must_use]
  pub fn tasks(&self) -> &BTreeMap<TaskId, Task> {
    &self.tasks
  }

  pub fn thread(&self, id: ThreadId) -> Result<&Thread, StateError> {
    self
      .threads
      .get(&id)
      .context(state_error::ThreadNotFound { id })
  }

  fn thread_archived(&mut self, id: ThreadId) -> Result<(), StateError> {
    self.idle_thread(id)?;

    let thread = self.thread_mut(id)?;

    ensure! {
      !thread.archived,
      state_error::ThreadArchived { id },
    }

    thread.archived = true;

    if let ThreadState::Open(open) = &mut thread.state {
      open.queue = QueueState::Flowing;
    }

    Ok(())
  }

  fn thread_closed(&mut self, id: ThreadId) -> Result<(), StateError> {
    ensure! {
      self.live_sessions(id).next().is_none(),
      state_error::ThreadSessionsRunning { id },
    }

    self.open_thread(id)?.state = ThreadState::Closed;

    Ok(())
  }

  fn thread_created(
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

    self.project(project)?;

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
        maker: None,
        named: None,
        parent,
        project,
        pull_request: None,
        remote: None,
        renamed: false,
        request: WorktreeRequest::default(),
        setup: Setup::default(),
        state: ThreadState::Open(Open::default()),
        title: title.into(),
        uncommitted: false,
        upstream: None,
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

  fn thread_deleted(&mut self, id: ThreadId) -> Result<(), StateError> {
    ensure! {
      self.live_sessions(id).next().is_none(),
      state_error::ThreadSessionsRunning { id },
    }

    self.idle_thread(id)?;

    self.threads.remove(&id);

    self.contexts.remove(&id);

    self.runs.remove(id);

    self.sessions.retain(|_, session| session.thread != id);

    let sessions = &self.sessions;

    self
      .approvals
      .retain(|approval| sessions.contains_key(&approval.session));

    self
      .tasks
      .retain(|_, task| task.parent != id && task.child != id);

    let runs = self.runs.all();

    for thread in self.threads.values_mut() {
      if thread.maker == Some(id) {
        thread.maker = None;
      }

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

    let runs = self.runs.all();

    for session in self.sessions.values_mut() {
      session.since = session.since.filter(|run| runs.contains_key(run));
    }

    for automation in self.automations.values_mut() {
      automation.runs.retain(|run| runs.contains_key(run));

      if automation.thread == Some(id) {
        automation.thread = None;
      }
    }

    Ok(())
  }

  fn thread_forked(
    &mut self,
    id: ThreadId,
    maker: Option<ThreadId>,
    run: RunId,
  ) -> Result<(), StateError> {
    if let Some(maker) = maker {
      self.thread(maker)?;
    }

    let target = self.run_mut(run)?;

    ensure! {
      !target.state.is_active(),
      state_error::RunActive { id: run },
    }

    let source = target.thread;

    let mut runs = self
      .conversation(source)
      .into_iter()
      .map(|(id, _)| id)
      .collect::<Vec<RunId>>();

    if let Some(position) = runs.iter().position(|id| *id == run) {
      runs.truncate(position + 1);
    }

    self.inherit(
      id,
      Fork {
        runs,
        side: false,
        thread: source,
      },
    )?;

    self.thread_mut(id)?.maker = maker;

    Ok(())
  }

  fn thread_mut(&mut self, id: ThreadId) -> Result<&mut Thread, StateError> {
    self
      .threads
      .get_mut(&id)
      .context(state_error::ThreadNotFound { id })
  }

  fn thread_pinned(&mut self, id: ThreadId) -> Result<(), StateError> {
    let open = self.open(id)?;

    ensure! {
      !open.pinned,
      state_error::ThreadPinned { id },
    }

    open.pinned = true;

    Ok(())
  }

  fn thread_renamed(
    &mut self,
    id: ThreadId,
    title: &str,
  ) -> Result<(), StateError> {
    ensure! {
      !title.trim().is_empty(),
      state_error::ThreadTitleEmpty { id },
    }

    let thread = self.thread_mut(id)?;

    thread.renamed = true;

    thread.title = title.into();

    Ok(())
  }

  fn thread_reopened(&mut self, id: ThreadId) -> Result<(), StateError> {
    let thread = self.thread_mut(id)?;

    ensure! {
      thread.state == ThreadState::Closed,
      state_error::ThreadOpen { id },
    }

    thread.state = ThreadState::Open(Open {
      returned: true,
      ..Open::default()
    });

    thread.setup = Setup::default();

    thread.worktree_state = match thread.worktree_state {
      WorktreeState::Adding | WorktreeState::Ready | WorktreeState::Removed => {
        WorktreeState::Adding
      }
      WorktreeState::Cancelled
      | WorktreeState::Failed { .. }
      | WorktreeState::Setup => WorktreeState::Setup,
    };

    Ok(())
  }

  fn thread_rewound(
    &mut self,
    run: RunId,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    self.open_thread(thread)?;

    self.thread_run(thread, run)?;

    ensure! {
      !self.active(thread),
      state_error::ThreadRunning { id: thread },
    }

    self.open(thread)?.queue = QueueState::Flowing;

    self.contexts.remove(&thread);

    self.runs.rewind(thread, run);

    for session in self.sessions.values_mut() {
      if session.thread == thread {
        session.native = None;
      }
    }

    Ok(())
  }

  pub fn thread_run(
    &self,
    thread: ThreadId,
    run: RunId,
  ) -> Result<&Run, StateError> {
    self
      .runs()
      .get(&run)
      .filter(|candidate| candidate.thread == thread)
      .context(state_error::RunNotFound { id: run })
  }

  fn thread_titled(
    &mut self,
    id: ThreadId,
    title: &str,
  ) -> Result<(), StateError> {
    ensure! {
      !title.trim().is_empty(),
      state_error::ThreadTitleEmpty { id },
    }

    let thread = self.thread_mut(id)?;

    ensure! {
      !thread.renamed,
      state_error::ThreadRenamed { id },
    }

    thread.title = title.into();

    Ok(())
  }

  fn thread_unarchived(&mut self, id: ThreadId) -> Result<(), StateError> {
    let thread = self.thread_mut(id)?;

    ensure! {
      thread.archived,
      state_error::ThreadNotArchived { id },
    }

    thread.archived = false;

    if let ThreadState::Open(open) = &mut thread.state {
      open.returned = true;
    }

    Ok(())
  }

  fn thread_unpinned(&mut self, id: ThreadId) -> Result<(), StateError> {
    match &mut self.thread_mut(id)?.state {
      ThreadState::Open(open) if open.pinned => open.pinned = false,
      ThreadState::Closed | ThreadState::Open(_) => {
        return state_error::ThreadNotPinned { id }.fail();
      }
    }

    Ok(())
  }

  fn thread_unread(&mut self, id: ThreadId) -> Result<(), StateError> {
    let thread = self.thread_mut(id)?;

    ensure! {
      thread.viewed.is_some(),
      state_error::ThreadUnread { id },
    }

    thread.viewed = None;

    Ok(())
  }

  pub fn thread_usage(
    &self,
    thread: ThreadId,
  ) -> impl DoubleEndedIterator<Item = &UsageEntry> {
    self.usage.iter().filter(move |entry| {
      self
        .sessions
        .get(&entry.session)
        .is_some_and(|session| session.thread == thread)
    })
  }

  fn thread_viewed(
    &mut self,
    run: RunId,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    self.thread_run(thread, run)?;

    let viewed = self.thread(thread)?.viewed;

    if viewed.and_then(|viewed| self.runs.position(thread, viewed))
      < self.runs.position(thread, run)
    {
      self.thread_mut(thread)?.viewed = Some(run);
    }

    Ok(())
  }

  fn thread_woke(&mut self, id: ThreadId) -> Result<(), StateError> {
    match &mut self.thread_mut(id)?.state {
      ThreadState::Open(open) if open.snoozed.is_some() => {
        open.returned = true;
        open.snoozed = None;
      }
      ThreadState::Closed | ThreadState::Open(_) => {
        return state_error::ThreadNotSnoozed { id }.fail();
      }
    }

    Ok(())
  }

  pub fn threads(&self) -> &BTreeMap<ThreadId, Thread> {
    &self.threads
  }

  pub fn threads_of(
    &self,
    project: ProjectId,
  ) -> impl DoubleEndedIterator<Item = (ThreadId, &Thread)> {
    self
      .threads
      .iter()
      .filter(move |(_, thread)| thread.project == project)
      .map(|(id, thread)| (*id, thread))
  }

  pub fn unread(&self, id: ThreadId) -> Option<RunId> {
    let viewed = self.threads.get(&id)?.viewed;

    self
      .runs_of(id)
      .rfind(|(_, run)| !run.state.is_active())
      .map(|(run, _)| run)
      .filter(|run| viewed != Some(*run))
  }

  pub fn unshared(&self, id: ThreadId) -> Result<(), StateError> {
    ensure!(!self.worktree_busy(id), state_error::WorktreeShared { id });

    Ok(())
  }

  pub fn unsteered(&self, id: RunId) -> Result<(), StateError> {
    let run = self.run(id)?;

    ensure! {
      run.state != RunState::Queued
        || !run.steer
        || self.running(run.thread).is_none(),
      state_error::RunSteering { id },
    }

    Ok(())
  }

  fn usable(&self, id: ThreadId) -> Result<(), StateError> {
    let thread = self.thread(id)?;

    ensure!(thread.is_open(), state_error::ThreadClosed { id });

    ensure! {
      thread.worktree_state == WorktreeState::Ready,
      state_error::WorktreeNotReady { id },
    }

    Ok(())
  }

  pub fn usage(&self) -> &[UsageEntry] {
    &self.usage
  }

  pub fn usage_between(
    &self,
    start: Timestamp,
    end: Timestamp,
  ) -> &[UsageEntry] {
    let first = self.usage.partition_point(|entry| entry.at < start);

    let last = self.usage.partition_point(|entry| entry.at < end);

    &self.usage[first..last.max(first)]
  }

  fn usage_recorded(
    &mut self,
    at: Timestamp,
    run: RunId,
    usage: &Usage,
  ) -> Result<(), StateError> {
    let running = self.running_run(run)?;

    let thread = running.thread;

    let session = running
      .session
      .context(state_error::RunFinished { id: run })?;

    let harness = self
      .sessions
      .get(&session)
      .context(state_error::SessionNotFound { id: session })?
      .harness
      .clone();

    if let Some(context) = usage.context {
      self.contexts.insert(thread, context);
    }

    let index = self.usage.partition_point(|entry| entry.at <= at);

    self.usage.insert(
      index,
      UsageEntry {
        at,
        harness,
        run,
        session,
        usage: usage.clone(),
      },
    );

    Ok(())
  }

  fn working(&self, id: ThreadId) -> bool {
    self.active(id)
      || self
        .threads
        .get(&id)
        .is_some_and(|thread| thread.resuming().is_some())
      || self.threads.iter().any(|(child, thread)| {
        thread.parent == Some(id) && self.working(*child)
      })
  }

  #[must_use]
  pub fn worktree_busy(&self, thread: ThreadId) -> bool {
    let Some(Thread { worktree, .. }) = self.threads.get(&thread) else {
      return false;
    };

    self.threads.iter().any(|(id, other)| {
      *id != thread && other.worktree == *worktree && self.active(*id)
    })
  }

  fn worktree_cancelled(&mut self, id: ThreadId) -> Result<(), StateError> {
    let thread = self.thread_mut(id)?;

    ensure! {
      thread.worktree_state.pending(),
      state_error::WorktreeNotAdding { id },
    }

    thread.setup.finish(StageStatus::Cancelled);

    thread.worktree_state = WorktreeState::Cancelled;

    Ok(())
  }

  fn worktree_cleaned(
    &mut self,
    id: CleanupId,
    entry: &CleanupEntry,
  ) -> Result<(), StateError> {
    let cleanup = self
      .cleanup
      .as_mut()
      .filter(|cleanup| cleanup.id == id)
      .context(state_error::CleanupNotFound { id })?;

    ensure! {
      cleanup.pending.remove(&entry.thread),
      state_error::CleanupNotPending { id, thread: entry.thread },
    }

    cleanup.entries.push(entry.clone());

    if let CleanupOutcome::Removed { .. } = entry.outcome
      && let Some(thread) = self.threads.get_mut(&entry.thread)
    {
      thread.worktree_state = WorktreeState::Removed;
    }

    Ok(())
  }

  fn worktree_commit_failed(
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

  fn worktree_commit_phase(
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

  fn worktree_committed(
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

  fn worktree_committing(&mut self, id: ThreadId) -> Result<(), StateError> {
    self.committable(id)?;

    self.thread_mut(id)?.commit = Some(CommitState::Committing {
      phase: CommitPhase::Queued,
    });

    Ok(())
  }

  fn worktree_requested(
    &mut self,
    request: &WorktreeRequest,
    id: ThreadId,
  ) -> Result<(), StateError> {
    let thread = self.thread_mut(id)?;

    match thread.worktree_state {
      WorktreeState::Adding | WorktreeState::Removed | WorktreeState::Setup => {
      }
      WorktreeState::Cancelled | WorktreeState::Failed { .. } => {
        return state_error::WorktreeNotAdding { id }.fail();
      }
      WorktreeState::Ready => thread.base.clone_from(&request.base),
    }

    thread.request.clone_from(request);

    Ok(())
  }

  fn worktree_retried(&mut self, id: ThreadId) -> Result<(), StateError> {
    let thread = self.open_thread(id)?;

    match thread.worktree_state {
      WorktreeState::Cancelled | WorktreeState::Failed { .. } => {}
      WorktreeState::Adding
      | WorktreeState::Ready
      | WorktreeState::Removed
      | WorktreeState::Setup => {
        return state_error::WorktreeNotFailed { id }.fail();
      }
    }

    thread.setup = Setup::default();

    thread.worktree_state = WorktreeState::Setup;

    Ok(())
  }
}
