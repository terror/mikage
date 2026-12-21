use super::*;

mod approvals;
mod automations;
mod harnesses;
mod lookup;
mod projects;
mod runs;
mod sessions;
mod settings;
mod tasks;
#[cfg(test)]
mod tests;
mod threads;
mod worktrees;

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
      Event::WorktreeCommitting {
        pr, push, thread, ..
      } => self.worktree_committing(*pr, *push, *thread),
      Event::WorktreeFailed { message, thread } => {
        self.worktree_failed(message, *thread)
      }
      Event::WorktreeSetup { command, thread } => {
        self.worktree_setup(command, *thread)
      }
    }
  }

  pub fn approvals(&self) -> &BTreeMap<ApprovalId, Approval> {
    &self.approvals
  }

  pub fn automations(&self) -> &BTreeMap<AutomationId, Automation> {
    &self.automations
  }

  pub fn check(&self) -> Result<(), StateError> {
    for (id, approval) in self.pending_approvals() {
      ensure! {
        self.session_run(approval.session).is_some(),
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

  #[must_use]
  pub fn conversation(&self, thread: ThreadId) -> Vec<(RunId, &Run)> {
    self
      .threads
      .get(&thread)
      .and_then(|thread| thread.fork.as_ref())
      .into_iter()
      .flat_map(|fork| &fork.runs)
      .filter_map(|id| Some((*id, self.runs.get(id)?)))
      .chain(
        self
          .runs
          .iter()
          .filter(|(_, run)| run.thread == thread && !run.rewound)
          .map(|(id, run)| (*id, run)),
      )
      .collect()
  }

  pub fn harnesses(&self) -> &BTreeMap<HarnessName, Probe> {
    &self.harnesses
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

  pub fn threads(&self) -> &BTreeMap<ThreadId, Thread> {
    &self.threads
  }

  pub fn unread(&self, id: ThreadId) -> Option<RunId> {
    let viewed = self.threads.get(&id)?.viewed;

    self
      .runs
      .iter()
      .rfind(|(_, run)| run.thread == id && !run.state.is_active())
      .map(|(run, _)| *run)
      .filter(|run| viewed < Some(*run))
  }
}
