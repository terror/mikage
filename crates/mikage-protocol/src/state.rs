use super::*;

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
  approvals: Approvals,
  automations: BTreeMap<AutomationId, Automation>,
  cleanup: Option<Cleanup>,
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
        self.approval_expired(*id, reason)
      }
      Event::ApprovalRequested {
        detail,
        id,
        input,
        options,
        session,
        title,
      } => {
        self.approval_requested(detail, *id, *input, options, *session, title)
      }
      Event::ApprovalResolved { id, response } => {
        self.approval_resolved(*id, response)
      }
      Event::AutomationCreated {
        id,
        next,
        spec,
        thread,
      } => self.automation_created(*id, *next, spec, *thread),
      Event::AutomationDeleted { id } => self.automation_deleted(*id),
      Event::AutomationPaused { id } => self.automation_paused(*id),
      Event::AutomationResumed { id, next } => {
        self.automation_resumed(*id, *next)
      }
      Event::AutomationSkipped { id, next, reason } => {
        self.automation_skipped(*id, *next, reason)
      }
      Event::AutomationThreaded { id, thread } => {
        self.automation_threaded(*id, *thread)
      }
      Event::AutomationTriggered {
        id,
        next,
        run,
        thread,
      } => self.automation_triggered(*id, *next, *run, *thread),
      Event::AutomationUpdated { id, next, spec } => {
        self.automation_updated(*id, *next, spec)
      }
      Event::CleanupStarted {
        entries,
        id,
        threads,
      } => self.cleanup_started(entries, *id, threads),
      Event::HarnessProbed { harness, probe } => {
        self.harness_probed(harness, probe);
        Ok(())
      }
      Event::HarnessRemoved { harness } => {
        self.harnesses.remove(harness);
        Ok(())
      }
      Event::ItemUpdated { index, item, run } => {
        self.item_updated(*index, item, *run)
      }
      Event::ProjectCreated { id, name, root } => {
        self.project_created(*id, name, root)
      }
      Event::ProjectRemoved { id } => self.project_removed(*id),
      Event::PullRequestOpened {
        pull_request,
        thread,
      } => self.pull_request_opened(pull_request, *thread),
      Event::QueuePaused { thread } => self.queue_paused(*thread),
      Event::QueueResumed { thread } => self.queue_resumed(*thread),
      Event::RunCancelled { id } => self.run_cancelled(*id),
      Event::RunCheckpointed { checkpoint, id } => {
        self.run_checkpointed(checkpoint, *id)
      }
      Event::RunCompleted {
        id,
        stop_reason,
        transcript,
      } => self.run_completed(*id, *stop_reason, transcript),
      Event::RunDiffed {
        checkpoint,
        files,
        id,
      } => self.run_diffed(checkpoint, files, *id),
      Event::RunFailed {
        id,
        message,
        transcript,
      } => self.run_failed(*id, message, transcript),
      Event::RunQueued {
        attachments,
        id,
        origin,
        prompt,
        steer,
        thread,
      } => self.run_queued(attachments, *id, *origin, prompt, *steer, *thread),
      Event::RunStarted {
        id,
        prompt,
        session,
      } => self.run_started(*id, prompt, *session),
      Event::ScratchCreated { id, root } => self.scratch_created(*id, root),
      Event::SessionCommands { commands, id } => {
        self.session_commands(commands, *id)
      }
      Event::SessionConfigured { id, options } => {
        self.session_configured(*id, options)
      }
      Event::SessionEnded { id } => self.session_ended(*id),
      Event::SessionJobs { id, jobs } => self.session_jobs(*id, jobs),
      Event::SessionStarted {
        capabilities,
        harness,
        id,
        native,
        thread,
      } => self.session_started(
        capabilities,
        harness,
        *id,
        native.as_deref(),
        *thread,
      ),
      Event::SettingChanged { key, scope, value } => {
        self.setting_changed(key, *scope, value.as_ref())
      }
      Event::StepsSummarized {
        first,
        run,
        summary,
      } => self.steps_summarized(*first, *run, summary),
      Event::TaskAcknowledged { id } => self.task_acknowledged(*id),
      Event::TaskCreated {
        child,
        id,
        parent,
        parent_run,
        run,
        title,
      } => self.task_created(*child, *id, *parent, *parent_run, *run, title),
      Event::TaskEnded { id, state, wake } => {
        self.task_ended(*id, state, *wake)
      }
      Event::ThreadArchived { id } => self.thread_archived(*id),
      Event::ThreadClosed { id } => self.thread_closed(*id),
      Event::ThreadConfigured { id, option, value } => {
        self.thread_configured(*id, option, value)
      }
      Event::ThreadCreated {
        id,
        parent,
        pending,
        project,
        title,
        worktree,
      } => {
        self.thread_created(*id, *parent, *pending, *project, title, worktree)
      }
      Event::ThreadDeleted { id } => self.thread_deleted(*id),
      Event::ThreadForked { id, run } => self.thread_forked(*id, *run),
      Event::ThreadPinned { id } => self.thread_pinned(*id),
      Event::ThreadRenamed { id, title } => self.thread_renamed(*id, title),
      Event::ThreadReopened { id } => self.thread_reopened(*id),
      Event::ThreadRewound { run, thread } => {
        self.thread_rewound(*run, *thread)
      }
      Event::ThreadSnoozed { id, until } => self.thread_snoozed(*id, *until),
      Event::ThreadTitled { id, title } => self.thread_titled(*id, title),
      Event::ThreadUnarchived { id } => self.thread_unarchived(*id),
      Event::ThreadUnpinned { id } => self.thread_unpinned(*id),
      Event::ThreadViewed { run, thread } => self.thread_viewed(*run, *thread),
      Event::ThreadWoke { id } => self.thread_woke(*id),
      Event::QuotaUpdated { at, quota, session } => {
        self.quota_updated(*at, quota, *session)
      }
      Event::UsageRecorded { at, run, usage } => {
        self.usage_recorded(*at, *run, usage)
      }
      Event::WorktreeAdded {
        base,
        branch,
        remote,
        thread,
      } => self.worktree_added(
        base.as_deref(),
        branch.as_deref(),
        remote.as_deref(),
        *thread,
      ),
      Event::WorktreeCleaned { cleanup, entry } => {
        self.worktree_cleaned(*cleanup, entry)
      }
      Event::WorktreeBranched {
        branch,
        remote,
        thread,
      } => {
        self.worktree_branched(branch.as_deref(), remote.as_deref(), *thread)
      }
      Event::WorktreeChanged {
        files,
        thread,
        uncommitted,
      } => self.worktree_changed(files, *thread, *uncommitted),
      Event::WorktreeCommitFailed {
        commit,
        message,
        thread,
      } => self.worktree_commit_failed(commit.as_deref(), message, *thread),
      Event::WorktreeCommitPhase { phase, thread } => {
        self.worktree_commit_phase(*phase, *thread)
      }
      Event::WorktreeCommitted {
        commit,
        pushed,
        thread,
      } => self.worktree_committed(commit, *pushed, *thread),
      Event::WorktreeCommitting { thread, .. } => {
        self.worktree_committing(*thread)
      }
      Event::WorktreeFailed { message, thread } => {
        self.worktree_failed(message, *thread)
      }
      Event::WorktreeSetup { command, thread } => {
        self.worktree_setup(command, *thread)
      }
    }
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
        next,
        paused: false,
        runs: Vec::new(),
        skipped: None,
        spec: spec.clone(),
        thread,
      },
    );

    Ok(())
  }

  fn automation_deleted(&mut self, id: AutomationId) -> Result<(), StateError> {
    self
      .automations
      .remove(&id)
      .context(state_error::AutomationNotFound { id })?;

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
      !automation.paused,
      state_error::AutomationPaused { id },
    }

    automation.next = None;

    automation.paused = true;

    Ok(())
  }

  fn automation_resumed(
    &mut self,
    id: AutomationId,
    next: Option<Timestamp>,
  ) -> Result<(), StateError> {
    let automation = self.automation_mut(id)?;

    ensure! {
      automation.paused,
      state_error::AutomationNotPaused { id },
    }

    automation.next = next;

    automation.paused = false;

    Ok(())
  }

  fn automation_skipped(
    &mut self,
    id: AutomationId,
    next: Option<Timestamp>,
    reason: &str,
  ) -> Result<(), StateError> {
    let automation = self.automation_mut(id)?;

    automation.next = next;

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

    automation.next = next;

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

    automation.next = next;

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

  pub fn check(&self) -> Result<(), StateError> {
    for (id, approval) in self.pending_approvals() {
      ensure! {
        self.session_run(approval.session).is_some(),
        state_error::ApprovalOrphaned { id },
      }
    }

    let mut threads = BTreeSet::new();

    for run in self.runs.all().values() {
      ensure! {
        run.state != RunState::Running || threads.insert(run.thread),
        state_error::ThreadBusy { id: run.thread },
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
    let candidate = self
      .threads
      .get(&thread)
      .context(state_error::ThreadNotFound { id: thread })?;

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
      matches!(thread.commit, Some(CommitState::Committing { .. })),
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

  fn end_run(&mut self, id: RunId, state: RunState, reason: &str) {
    if let Some(run) = self.runs.get_mut(id) {
      run.state = state;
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

  fn harness_probed(&mut self, harness: &HarnessName, probe: &Probe) {
    self.harnesses.insert(harness.clone(), probe.clone());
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
    ensure! {
      self.threads.contains_key(&id),
      state_error::ThreadNotFound { id },
    }

    ensure! {
      !self.active(id),
      state_error::ThreadRunning { id },
    }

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

  fn project_created(
    &mut self,
    id: ProjectId,
    name: &str,
    root: &Utf8Path,
  ) -> Result<(), StateError> {
    self.create_project(
      id,
      Project {
        name: name.into(),
        root: root.into(),
        scratch: false,
      },
    )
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

  fn pull_request_opened(
    &mut self,
    pull_request: &PullRequest,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    self.thread_mut(thread)?.pull_request = Some(pull_request.clone());

    Ok(())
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
      !open.paused,
      state_error::QueuePaused { id },
    }

    open.paused = true;

    Ok(())
  }

  fn queue_resumed(&mut self, id: ThreadId) -> Result<(), StateError> {
    self.open(id)?.paused = false;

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

  pub fn run(&self, id: RunId) -> Result<&Run, StateError> {
    self
      .runs()
      .get(&id)
      .context(state_error::RunNotFound { id })
  }

  fn run_cancelled(&mut self, id: RunId) -> Result<(), StateError> {
    self.queued_run(id)?.state = RunState::Cancelled;

    Ok(())
  }

  fn run_checkpointed(
    &mut self,
    checkpoint: &str,
    id: RunId,
  ) -> Result<(), StateError> {
    self.queued_run(id)?.checkpoint = Some(checkpoint.into());

    Ok(())
  }

  fn run_completed(
    &mut self,
    id: RunId,
    stop_reason: StopReason,
    transcript: &Transcript,
  ) -> Result<(), StateError> {
    let run = self.running_run(id)?;

    if !transcript.is_empty() {
      run.transcript.clone_from(transcript);
    }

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
    message: &str,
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

    self.end_run(
      id,
      RunState::Failed {
        message: message.into(),
      },
      message,
    );

    Ok(())
  }

  fn run_mut(&mut self, id: RunId) -> Result<&mut Run, StateError> {
    self
      .runs
      .get_mut(id)
      .context(state_error::RunNotFound { id })
  }

  fn run_queued(
    &mut self,
    attachments: &[Attachment],
    id: RunId,
    origin: Origin,
    prompt: &str,
    steer: bool,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    ensure! {
      !self.runs().contains_key(&id),
      state_error::RunExists { id },
    }

    self.open_thread(thread)?;

    self.runs.insert(
      id,
      Run {
        attachments: attachments.to_vec(),
        origin,
        steer,
        ..Run::queued(thread, prompt.into())
      },
    );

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

    self.runs.start(thread, id);

    let run = self.runs.get_mut(id).unwrap();

    run.session = Some(session);

    run.state = RunState::Running;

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

  fn session_commands(
    &mut self,
    commands: &[SlashCommand],
    id: SessionId,
  ) -> Result<(), StateError> {
    commands.clone_into(&mut self.running_session(id)?.commands);

    Ok(())
  }

  fn session_configured(
    &mut self,
    id: SessionId,
    options: &[ConfigOption],
  ) -> Result<(), StateError> {
    options.clone_into(&mut self.running_session(id)?.options);

    Ok(())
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

    session.state = SessionState::Ended;

    Ok(())
  }

  fn session_jobs(
    &mut self,
    id: SessionId,
    jobs: &[Job],
  ) -> Result<(), StateError> {
    jobs.clone_into(&mut self.running_session(id)?.jobs);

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

  pub fn task(&self, id: TaskId) -> Result<&Task, StateError> {
    self
      .tasks
      .get(&id)
      .context(state_error::TaskNotFound { id })
  }

  fn task_acknowledged(&mut self, id: TaskId) -> Result<(), StateError> {
    self.task_mut(id)?.acknowledged = true;

    Ok(())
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
        acknowledged: false,
        child,
        outcome: None,
        parent,
        parent_run,
        run,
        title: title.into(),
        wake: None,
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
      task.outcome.is_none(),
      state_error::TaskFinished { id },
    }

    task.outcome = Some(outcome.clone());

    task.wake = wake;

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

  fn thread_configured(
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
        parent,
        project,
        pull_request: None,
        remote: None,
        renamed: false,
        state: ThreadState::Open(Open::default()),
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
    run: RunId,
  ) -> Result<(), StateError> {
    let target = self.run_mut(run)?;

    ensure! {
      !target.state.is_active(),
      state_error::RunActive { id: run },
    }

    let source = target.thread;

    ensure! {
      self.open_thread(id)?.fork.is_none()
        && self.runs_of(id).next().is_none(),
      state_error::ThreadNotEmpty { id },
    }

    let mut runs = self
      .conversation(source)
      .into_iter()
      .map(|(id, _)| id)
      .collect::<Vec<RunId>>();

    if let Some(position) = runs.iter().position(|id| *id == run) {
      runs.truncate(position + 1);
    }

    let Thread {
      config, harness, ..
    } = self.threads[&source].clone();

    let thread = self.thread_mut(id)?;

    thread.config = config;

    thread.fork = Some(Fork {
      runs,
      thread: source,
    });

    thread.harness = harness;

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

    thread.state = ThreadState::Open(Open::default());

    thread.worktree_state = match thread.worktree_state {
      WorktreeState::Adding | WorktreeState::Ready | WorktreeState::Removed => {
        WorktreeState::Adding
      }
      WorktreeState::Failed { .. } | WorktreeState::Setup { .. } => {
        WorktreeState::Setup { command: None }
      }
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

  fn thread_snoozed(
    &mut self,
    id: ThreadId,
    until: Timestamp,
  ) -> Result<(), StateError> {
    self.open(id)?.snoozed = Some(until);

    Ok(())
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
      ThreadState::Open(open) if open.snoozed.is_some() => open.snoozed = None,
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

  fn worktree_added(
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

  fn worktree_branched(
    &mut self,
    branch: Option<&str>,
    remote: Option<&str>,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    let thread = self.open_thread(thread)?;
    thread.branch = branch.map(Into::into);
    thread.remote = remote.map(Into::into);

    Ok(())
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

  fn worktree_changed(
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
      phase: CommitPhase::Queued,
    });

    Ok(())
  }

  fn worktree_failed(
    &mut self,
    message: &str,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    self.adding_worktree(thread)?.worktree_state = WorktreeState::Failed {
      message: message.into(),
    };

    Ok(())
  }

  fn worktree_setup(
    &mut self,
    command: &str,
    thread: ThreadId,
  ) -> Result<(), StateError> {
    self.adding_worktree(thread)?.worktree_state = WorktreeState::Setup {
      command: Some(command.into()),
    };

    Ok(())
  }
}
