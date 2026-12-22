use super::*;

#[derive(Clone)]
pub struct Orchestrator(Arc<Inner>);

struct Inner {
  cleaning: tokio::sync::Mutex<()>,
  data: Utf8PathBuf,
  diffing: tokio::sync::Mutex<()>,
  driver: Box<dyn Driver>,
  failed: watch::Sender<Option<Failure>>,
  #[cfg(test)]
  fuse: std::sync::atomic::AtomicU64,
  gh: Mutex<Utf8PathBuf>,
  harnesses: Harnesses,
  monitor: Monitor,
  notices: broadcast::Sender<Notice>,
  notify: Notify,
  rewinding: Mutex<HashMap<CommandId, oneshot::Sender<Result<(), String>>>>,
  schedule: Notify,
  sessions: Sessions,
  state: watch::Sender<State>,
  store: Mutex<Store>,
  streams: Streams,
  summarizing: Mutex<HashMap<RunId, Summarizing>>,
  timing: Timing,
  tools: OnceLock<Arc<dyn ToolServer>>,
  waiting: Mutex<Vec<TaskId>>,
  worktrees: Worktrees,
}

impl Orchestrator {
  const ANSWER: usize = 8000;

  const DATABASE: &str = "mikage.redb";

  const LOGS: &str = "logs";

  const MAX_CHILDREN: usize = 4;

  const MAX_DEPTH: usize = 2;

  const MISSED: &str =
    "missed a scheduled run because the server was not running at that time";

  const NOTICE_CAPACITY: usize = 1024;

  const SCRATCH: &str = "scratch";

  const SUMMARY_CALLS: usize = 3;

  const SUMMARY_TIMEOUT: Duration = Duration::from_secs(30);

  const TICK: Duration = Duration::from_mins(1);

  const TITLE_TIMEOUT: Duration = Duration::from_secs(30);

  const WAITING: &str = "the previous run is still queued";

  const WRITE_TIMEOUT: Duration = Duration::from_secs(60);

  pub fn acknowledge(&self, id: TaskId) -> Result {
    self.decide(|state| {
      let task = state.tasks().get(&id).context(error::TaskNotFound { id })?;

      if task.acknowledged {
        return Ok(((), Commit::new()));
      }

      let wake = task.wake.filter(|run| {
        state
          .runs()
          .get(run)
          .is_some_and(|run| run.state == RunState::Queued)
      });

      Ok((
        (),
        Commit::new()
          .event(Event::TaskAcknowledged { id })
          .events(wake.map(|id| Event::RunCancelled { id })),
      ))
    })
  }

  fn active(&self, thread: ThreadId) -> Option<RunId> {
    self.0.state.borrow().running(thread).map(|(id, _)| id)
  }

  async fn add_worktree(
    &self,
    id: ThreadId,
    thread: &Thread,
    base: Option<&str>,
    checkpoint: Option<&str>,
  ) -> Result<Vec<Event>> {
    let root = self.project(thread.project)?.root;

    let repository = Repository::open(&root).await?;

    let parent = match thread.parent {
      Some(parent) => Some(self.thread(parent)?.worktree)
        .filter(|parent| *parent != thread.worktree),
      None => None,
    };

    let branch = thread
      .branch
      .clone()
      .or_else(|| {
        self
          .0
          .state
          .borrow()
          .threads()
          .values()
          .filter(|other| other.worktree == thread.worktree)
          .find_map(|other| other.branch.clone())
      })
      .unwrap_or_else(|| Worktrees::branch(id));

    let fresh = self
      .0
      .worktrees
      .add(
        &repository,
        &branch,
        &thread.worktree,
        base,
        parent.as_deref(),
      )
      .await?;

    if let Some(checkpoint) = checkpoint {
      Repository::restore(&self.lease(id).await?, checkpoint).await?;
    }

    let unprepared =
      fresh || matches!(thread.worktree_state, WorktreeState::Setup { .. });

    let prepared = if unprepared {
      self.setup(id, &thread.worktree, &root).await
    } else {
      Ok(())
    };

    if fresh {
      repository.unlock_worktree(&thread.worktree).await?;
    }

    if let Err(error) = prepared {
      return Ok(vec![Event::WorktreeFailed {
        message: ErrorChain(&error).to_string(),
        thread: id,
      }]);
    }

    let head = Repository::head(&thread.worktree).await?;

    let mut events = vec![Event::WorktreeAdded {
      base: Some(base.map_or_else(|| head.clone(), Into::into)),
      branch: Repository::branch(&thread.worktree).await?,
      remote: repository.remote().await?,
      thread: id,
    }];

    if checkpoint.is_some() {
      let snapshot = Repository::snapshot(&thread.worktree, &head).await?;

      events.push(Event::WorktreeChanged {
        files: snapshot.changes,
        thread: id,
        uncommitted: snapshot.dirty,
      });
    }

    Ok(events)
  }

  fn admit(
    &self,
    state: &State,
    spec: &AutomationSpec,
    thread: Option<ThreadId>,
  ) -> Result {
    self.harness(&spec.harness)?;

    if let Some(thread) = thread {
      Self::lock(state, thread, &spec.harness)?;
    }

    Ok(())
  }

  fn adopt(
    &self,
    command: CommandId,
    id: AutomationId,
    spec: &AutomationSpec,
  ) -> (ThreadId, Commit) {
    let (thread, mut commit) =
      self.thread_created(command, spec.project, &spec.title, None);

    commit
      .events
      .extend(spec.config.iter().map(|(option, value)| {
        Event::ThreadConfigured {
          id: thread,
          option: option.clone(),
          value: value.clone(),
        }
      }));

    commit.events.push(Event::AutomationThreaded { id, thread });

    (thread, commit)
  }

  fn answer(run: &Run) -> String {
    run
      .transcript
      .items()
      .iter()
      .rev()
      .find_map(|item| match item {
        Item::Message { text } => {
          Some(text.chars().take(Self::ANSWER).collect::<String>())
        }
        Item::Plan { .. } | Item::Thought { .. } | Item::ToolCall { .. } => {
          None
        }
      })
      .unwrap_or_default()
  }

  pub(crate) fn append(&self, event: Event) -> Result {
    self.decide(|_| Ok(((), Commit::new().event(event))))
  }

  pub fn archive_thread(&self, id: ThreadId, archived: bool) -> Result {
    self.append(if archived {
      Event::ThreadArchived { id }
    } else {
      Event::ThreadUnarchived { id }
    })
  }

  fn automation(state: &State, id: AutomationId) -> Result<&Automation> {
    state
      .automations()
      .get(&id)
      .context(error::AutomationNotFound { id })
  }

  #[cfg(test)]
  fn burn(&self) {
    if self
      .0
      .fuse
      .fetch_sub(1, std::sync::atomic::Ordering::Relaxed)
      == 0
    {
      panic!("crashed");
    }
  }

  pub async fn cancel(&self, id: RunId) -> Result {
    let run = self.decide(|state| {
      let run = state
        .runs()
        .get(&id)
        .cloned()
        .context(error::RunNotFound { id })?;

      let commit = match run.state {
        RunState::Cancelled
        | RunState::Completed { .. }
        | RunState::Failed { .. } => {
          return error::RunNotRunning { id }.fail();
        }
        RunState::Queued => Commit::new().event(Event::RunCancelled { id }),
        RunState::Running => Commit::new(),
      };

      Ok((run, commit))
    })?;

    if run.state == RunState::Queued {
      if run.steer
        && let Some(session) = self.live(run.thread)
      {
        self.session(session)?.interrupt(id).ok();
      }

      return Ok(());
    }

    let session = run.session.context(error::RunNotRunning { id })?;

    self.decline(session).await;

    self.session(session)?.interrupt(id).ok();

    Ok(())
  }

  fn cancel_queue(state: &State, thread: ThreadId) -> Vec<Event> {
    state
      .queue(thread)
      .into_iter()
      .map(|(run, _)| Event::RunCancelled { id: run })
      .collect()
  }

  fn cancel_queued(&self, thread: ThreadId) -> Result {
    self.decide(|state| {
      Ok(((), Commit::new().events(Self::cancel_queue(state, thread))))
    })
  }

  pub async fn cancel_task(&self, id: TaskId) -> Result {
    let tasks = {
      let state = self.0.state.borrow();

      ensure! {
        state.tasks().contains_key(&id),
        error::TaskNotFound { id },
      }

      let mut tasks = vec![id];

      let mut index = 0;

      while let Some(task) = tasks.get(index) {
        let child = state.tasks()[task].child;

        tasks.extend(
          state
            .tasks()
            .iter()
            .filter(|(_, task)| task.parent == child)
            .map(|(id, _)| *id),
        );

        index += 1;
      }

      tasks
        .into_iter()
        .filter(|task| state.tasks()[task].outcome.is_none())
        .map(|task| (task, state.tasks()[&task].child))
        .collect::<Vec<(TaskId, ThreadId)>>()
    };

    for (task, child) in tasks {
      self.record(&Event::TaskEnded {
        id: task,
        state: TaskOutcome::Cancelled,
        wake: None,
      });

      let runs = self
        .0
        .state
        .borrow()
        .runs_of(child)
        .filter(|(_, run)| run.state.is_active())
        .map(|(id, _)| id)
        .collect::<Vec<RunId>>();

      for run in runs {
        self.cancel(run).await.ok();
      }
    }

    Ok(())
  }

  async fn checkpoint(&self, thread: ThreadId, run: RunId) -> Result {
    let checkpoint = Worktrees::checkpoint(
      &self.thread(thread)?.worktree,
      thread,
      &run.to_string(),
    )
    .await?;

    self.append(Event::RunCheckpointed {
      checkpoint,
      id: run,
    })
  }

  async fn checkpoint_end(&self, run: RunId) -> Result {
    let Some((thread, start)) = self
      .0
      .state
      .borrow()
      .runs()
      .get(&run)
      .and_then(|run| Some((run.thread, run.checkpoint.clone()?)))
    else {
      return Ok(());
    };

    let worktree = self.thread(thread)?.worktree;

    let end =
      Worktrees::checkpoint(&worktree, thread, &format!("{run}-end")).await?;

    let files = Repository::changes(&worktree, &start, &end).await?;

    self.append(Event::RunDiffed {
      checkpoint: end,
      files,
      id: run,
    })
  }

  pub async fn clean(&self, command: CommandId) -> Result<CleanupId> {
    self
      .cleanup(command, true)
      .await?
      .context(error::CleanupOff)
  }

  async fn clean_worktree(
    &self,
    cleanup: CleanupId,
    thread: ThreadId,
    path: &Utf8Path,
  ) -> Result<Vec<Event>> {
    let found = self.thread(thread).ok();

    let gone = !path.exists()
      && found
        .as_ref()
        .is_none_or(|thread| !thread.worktree_state.pending());

    let outcome = match self.evaluate(thread, path).await? {
      Verdict::Keep { .. } | Verdict::Skip if gone => {
        CleanupOutcome::Removed { bytes: 0 }
      }
      Verdict::Keep { reason } => CleanupOutcome::Kept { reason },
      Verdict::Remove { branch, keep } => {
        let repository = match &found {
          Some(found) => {
            Repository::open(&self.project(found.project)?.root).await?
          }
          None => Repository::linked(path).await?,
        };

        let size = path.as_std_path().to_owned();

        let bytes = tokio::task::spawn_blocking(move || Worktrees::size(&size))
          .await
          .unwrap_or_default();

        if let Some(unsaved) =
          self.discard(&repository, thread, path, keep).await?
        {
          CleanupOutcome::Kept {
            reason: format!("has {unsaved}"),
          }
        } else {
          if let Some(branch) = branch {
            repository.delete_branch(&branch).await?;
          }

          if found.is_none() {
            Worktrees::forget(&repository, thread).await?;
          }

          CleanupOutcome::Removed { bytes }
        }
      }
      Verdict::Skip => CleanupOutcome::Kept {
        reason: "no rules apply".into(),
      },
    };

    Ok(vec![Event::WorktreeCleaned {
      cleanup,
      entry: CleanupEntry {
        outcome,
        path: path.into(),
        thread,
      },
    }])
  }

  async fn cleanup(
    &self,
    command: CommandId,
    manual: bool,
  ) -> Result<Option<CleanupId>> {
    let _cleaning = self.0.cleaning.lock().await;

    let (running, global, any, mut candidates) = {
      let state = self.0.state.borrow();

      let settings = state.settings();

      let global = settings.rules(None).is_some();

      (
        state
          .cleanup()
          .filter(|cleanup| !cleanup.done())
          .map(|cleanup| cleanup.id),
        global,
        global
          || state
            .projects()
            .keys()
            .any(|project| settings.rules(Some(*project)).is_some()),
        state
          .threads()
          .iter()
          .filter(|(_, thread)| settings.rules(Some(thread.project)).is_some())
          .map(|(id, thread)| (*id, thread.worktree.clone()))
          .collect::<Vec<(ThreadId, Utf8PathBuf)>>(),
      )
    };

    if running.is_some() {
      return Ok(running);
    }

    if !any {
      return Ok(None);
    }

    if global {
      candidates
        .extend(self.0.worktrees.orphans(self.0.state.borrow().threads()));
    }

    let mut entries = Vec::new();

    let mut threads = Vec::new();

    for (thread, path) in candidates {
      let outcome = match self.evaluate(thread, &path).await {
        Ok(Verdict::Keep { reason }) => CleanupOutcome::Kept { reason },
        Ok(Verdict::Remove { .. }) => {
          threads.push((thread, path));
          continue;
        }
        Ok(Verdict::Skip) => continue,
        Err(error) => CleanupOutcome::Failed {
          message: ErrorChain(&error).to_string(),
        },
      };

      entries.push(CleanupEntry {
        outcome,
        path,
        thread,
      });
    }

    if threads.is_empty() && !manual {
      return Ok(None);
    }

    let id = CleanupId::generate();

    let commit = Commit {
      enqueue: threads
        .iter()
        .map(|(thread, path)| {
          Self::enqueue(
            command,
            &Effect::CleanWorktree {
              cleanup: id,
              path: path.clone(),
              thread: *thread,
            },
          )
        })
        .collect(),
      events: vec![Event::CleanupStarted {
        entries,
        id,
        threads: threads.into_iter().map(|(thread, _)| thread).collect(),
      }],
      ..Commit::new()
    };

    self.decide(|_| Ok((Some(id), commit)))
  }

  pub async fn close_thread(&self, command: CommandId, id: ThreadId) -> Result {
    let thread = self.thread(id)?;

    self.cancel_queued(id)?;

    if let Some(run) = self.active(id) {
      self.cancel(run).await.ok();

      tokio::time::timeout(
        self.0.timing.stop,
        self.state().wait_for(|state| {
          state
            .runs()
            .get(&run)
            .is_none_or(|run| run.state != RunState::Running)
        }),
      )
      .await
      .ok();
    }

    self
      .end_threads(
        |_| vec![id],
        |state, _| Commit {
          enqueue: if Self::shared(state, id, &thread.worktree) {
            Vec::new()
          } else {
            vec![Self::enqueue(
              command,
              &Effect::RemoveWorktree { thread: id },
            )]
          },
          events: vec![Event::ThreadClosed { id }],
          ..Commit::default()
        },
      )
      .await
  }

  pub fn close_thread_after_turn(
    &self,
    command: CommandId,
    id: ThreadId,
  ) -> Result {
    self.decide(|state| {
      ensure! {
        state.threads().contains_key(&id),
        error::ThreadNotFound { id },
      }

      let effect = Effect::CloseThread { thread: id };

      Ok(((), Commit::new().enqueue(command, id, &effect)))
    })
  }

  pub fn commit_changes(
    &self,
    command: CommandId,
    thread: ThreadId,
    message: Option<&str>,
    publish: Publish,
  ) -> Result {
    let message = message
      .map(str::trim)
      .filter(|message| !message.is_empty())
      .map(str::to_owned);

    self.decide(|state| {
      let Thread { branch, remote, .. } = state
        .threads()
        .get(&thread)
        .context(error::ThreadNotFound { id: thread })?;

      ensure! {
        publish != Publish::PullRequest || remote.is_some(),
        error::PullRequestNoRemote { id: thread },
      }

      ensure! {
        publish != Publish::PullRequest || branch.is_some(),
        error::PullRequestDetached { id: thread },
      }

      ensure! {
        publish == Publish::Commit || remote.is_some(),
        error::NoRemote { id: thread },
      }

      let effect = Effect::Commit {
        message: message.clone(),
        publish,
        thread,
      };

      Ok((
        (),
        Commit::new()
          .enqueue(command, thread, &effect)
          .event(Event::WorktreeCommitting {
            message,
            publish,
            thread,
          })
          .receipt(command, &Response::Done),
      ))
    })
  }

  async fn commit_message(
    &self,
    id: ThreadId,
    thread: &Thread,
    lease: &Lease,
  ) -> Result<String> {
    self.phase(id, CommitPhase::Generating)?;

    Repository::stage(lease).await?;

    let (files, patch) = Repository::staged(&thread.worktree).await?;

    let prompt = CommitPrompt {
      branch: thread.branch.as_deref(),
      files: &files,
      patch: patch.as_deref(),
      subject_len: Reply::SUBJECT_LEN,
    }
    .render();

    let message = match self.write(thread, prompt).await {
      Ok(reply) => Reply(&reply).commit_message(),
      Err(error) => {
        eprintln!(
          "error: failed to generate a commit message for thread `{id}`: \
           {}",
          ErrorChain(&error)
        );
        thread.title.clone()
      }
    };

    Ok(message)
  }

  async fn commit_worktree(
    &self,
    id: ThreadId,
    thread: &Thread,
    message: Option<&str>,
    publish: Publish,
  ) -> Result<Vec<Event>> {
    let lease = self.lease(id).await?;

    let worktree = &thread.worktree;

    let remote = Repository::open(worktree).await?.remote().await?;

    let program = self.0.gh.lock().unwrap().clone();

    let github = GitHub {
      program: &program,
      timeout: self.0.timing.network,
      worktree,
    };

    if publish == Publish::PullRequest {
      let remote = remote
        .as_deref()
        .context(error::PullRequestNoRemote { id })?;

      github
        .check(remote, &Repository::url(worktree, remote).await?)
        .await?;
    }

    let dirty = Repository::dirty(worktree).await?;

    let made = match &thread.commit {
      Some(CommitState::Committing { phase }) => match phase {
        CommitPhase::Generating | CommitPhase::Queued => false,
        CommitPhase::Committing
        | CommitPhase::Describing
        | CommitPhase::Opening
        | CommitPhase::Pushing => true,
      },
      Some(CommitState::Committed { .. } | CommitState::Failed { .. })
      | None => false,
    };

    ensure! {
      dirty || made || publish != Publish::Commit,
      error::NothingToCommit { path: worktree },
    }

    let commit = if dirty {
      let message = match message {
        Some(message) => message.to_owned(),
        None => self.commit_message(id, thread, &lease).await?,
      };

      self.phase(id, CommitPhase::Committing)?;

      Repository::commit(&lease, &message).await?
    } else {
      Repository::head(worktree).await?
    };

    drop(lease);

    if publish == Publish::Commit {
      return Ok(vec![Event::WorktreeCommitted {
        commit,
        pushed: false,
        thread: id,
      }]);
    }

    let pushed = async {
      let remote = remote.context(error::NoRemote { id })?;

      self.phase(id, CommitPhase::Pushing)?;

      Repository::push(worktree, &remote, self.0.timing.network).await?;

      if publish == Publish::PullRequest {
        self.pull_request(id, thread, &github).await.map(Some)
      } else {
        Ok(None)
      }
    }
    .await;

    Ok(match pushed {
      Ok(pull_request) => pull_request
        .map(|pull_request| Event::PullRequestOpened {
          pull_request,
          thread: id,
        })
        .into_iter()
        .chain([Event::WorktreeCommitted {
          commit,
          pushed: true,
          thread: id,
        }])
        .collect(),
      Err(error) => vec![Event::WorktreeCommitFailed {
        commit: Some(commit),
        message: ErrorChain(&error).to_string(),
        thread: id,
      }],
    })
  }

  pub async fn configure(
    &self,
    thread: ThreadId,
    option: String,
    value: String,
  ) -> Result {
    self.append(Event::ThreadConfigured {
      id: thread,
      option: option.clone(),
      value: value.clone(),
    })?;

    if let Some(id) = self.live(thread) {
      let options = self.session(id)?.configure(option, value).await?;

      self.append(Event::SessionConfigured { id, options })?;
    }

    Ok(())
  }

  pub fn configure_settings(&self, changes: Vec<Change>) -> Result {
    let before = self.harnesses();

    let mut secrets = Vec::new();

    let mut events = Vec::new();

    for mut change in changes {
      let harness = match (&change.key, &change.value) {
        (SettingKey::Option { harness, .. }, _) => Some(harness.clone()),
        (SettingKey::Harness, Some(value)) => {
          value.text().and_then(|name| name.parse().ok())
        }
        _ => None,
      };

      if let Some(harness) = harness {
        ensure! {
          before.iter().any(|candidate| candidate.name == harness),
          error::HarnessNotFound { name: harness },
        }
      }

      match (&change.key, &change.value) {
        (SettingKey::Base { harness }, value) => {
          ensure! {
            !self.0.harnesses.builtin(&harness.to_string()),
            error::HarnessBuiltIn { name: harness.clone() },
          }

          if let Some(base) = value.as_ref().and_then(SettingValue::text) {
            ensure! {
              self.0.harnesses.builtin(base),
              error::HarnessNotBuiltIn { name: base },
            }
          }
        }
        (SettingKey::Secret { harness, variable }, value) => {
          let value = value
            .as_ref()
            .map(|value| {
              value
                .text()
                .map(str::to_owned)
                .context(error::SettingSecret {
                  key: change.key.clone(),
                })
            })
            .transpose()?;

          change.value = value.is_some().then_some(SettingValue::Bool(true));

          secrets.push((harness.clone(), variable.clone(), value));
        }
        _ => {}
      }

      events.push(Event::from(change));
    }

    self.decide(|state| {
      if !secrets.is_empty() {
        let mut state = state.clone();

        for event in &events {
          state.apply(event)?;
        }

        self.0.harnesses.set_secrets(secrets)?;
      }

      Ok(((), Commit::new().events(events)))
    })?;

    self.refresh_harnesses(&before);

    Ok(())
  }

  pub fn create_automation(
    &self,
    command: CommandId,
    spec: AutomationSpec,
    thread: Option<ThreadId>,
  ) -> Result<AutomationId> {
    let id = self.decide(|state| {
      self.admit(state, &spec, thread)?;

      let id = AutomationId::generate();

      Ok((
        id,
        Commit::new()
          .event(Event::AutomationCreated {
            id,
            next: Self::upcoming(&spec.schedule)?,
            spec,
            thread,
          })
          .receipt(command, &Response::AutomationCreated { automation: id }),
      ))
    })?;

    self.0.schedule.notify_one();

    Ok(id)
  }

  pub async fn create_thread(
    &self,
    command: CommandId,
    project: ProjectId,
    title: &str,
    base: Option<&str>,
  ) -> Result<ThreadId> {
    let root = self.project(project)?.root;

    let base = match base {
      Some(base) => Some(Repository::open(&root).await?.resolve(base).await?),
      None => None,
    };

    let (id, commit) = self.thread_created(command, project, title, base);

    let commit =
      commit.receipt(command, &Response::ThreadCreated { thread: id });

    self.decide(|_| Ok((id, commit)))
  }

  fn decide<T>(
    &self,
    build: impl FnOnce(&State) -> Result<(T, Commit)>,
  ) -> Result<T> {
    let mut store = self.0.store.lock().unwrap();

    let (value, commit) = build(&self.0.state.borrow())?;

    if commit == Commit::new() {
      return Ok(value);
    }

    #[cfg(test)]
    self.burn();

    let enqueued = !commit.enqueue.is_empty();

    let records =
      store.commit(Timestamp::now(), commit, &self.0.state.borrow())?;

    #[cfg(debug_assertions)]
    if let Err(error) = store.state().check() {
      panic!("commit broke an invariant: {error}");
    }

    self.0.state.send_modify(|state| {
      for record in &records {
        state.apply(&record.event).unwrap();
      }
    });

    for record in records {
      self.0.notices.send(Notice::Event(record)).ok();
    }

    if enqueued {
      self.0.notify.notify_one();
    }

    Ok(value)
  }

  async fn decline(&self, session: SessionId) {
    let approvals = self
      .0
      .state
      .borrow()
      .pending_approvals()
      .filter(|(_, approval)| approval.session == session)
      .map(|(approval, _)| approval)
      .collect::<Vec<ApprovalId>>();

    for approval in approvals {
      self
        .resolve(approval, ApprovalResponse::Declined)
        .await
        .ok();
    }
  }

  fn defaults(&self, thread: ThreadId, harness: &HarnessName) -> Result {
    self.decide(|state| {
      let current = state
        .threads()
        .get(&thread)
        .context(error::ThreadNotFound { id: thread })?;

      let events = state
        .settings()
        .config(Some(current.project), harness)
        .into_iter()
        .filter(|(option, value)| match current.config.get(option) {
          None => true,
          Some(chosen) => {
            current.parent.is_some() && Access::within(value, chosen)
          }
        })
        .map(|(option, value)| Event::ThreadConfigured {
          id: thread,
          option,
          value,
        });

      Ok(((), Commit::new().events(events)))
    })
  }

  pub fn delegate(
    &self,
    command: CommandId,
    delegation: Delegation,
  ) -> Result<Response> {
    let Delegation {
      harness,
      parent,
      prompt,
      title,
      workspace,
    } = delegation;

    self.harness(&harness)?;

    self.decide(|state| {
      let current = state
        .threads()
        .get(&parent)
        .context(error::ThreadNotFound { id: parent })?;

      let running = state
        .tasks()
        .values()
        .filter(|task| task.parent == parent && task.outcome.is_none())
        .count();

      ensure! {
        Self::depth(state, parent) < Self::MAX_DEPTH,
        error::DelegationDepth { max: Self::MAX_DEPTH },
      }

      ensure! {
        running < Self::MAX_CHILDREN,
        error::DelegationLimit { max: Self::MAX_CHILDREN, thread: parent },
      }

      let mode = state
        .live_sessions(parent)
        .flat_map(|(_, session)| &session.options)
        .find(|option| option.category == Some(Category::Mode));

      let (task, thread) = (TaskId::generate(), ThreadId::generate());

      let isolated = workspace == Workspace::Worktree;

      let worktree = if isolated {
        self.0.worktrees.path(thread)
      } else {
        current.worktree.clone()
      };

      let add = isolated.then(|| {
        Self::enqueue(
          command,
          &Effect::AddWorktree {
            base: None,
            checkpoint: None,
            thread,
          },
        )
      });

      let (run, queued) = Self::queued(
        command,
        thread,
        harness,
        Prompt {
          attachments: Vec::new(),
          origin: Origin::Task { task },
          steer: false,
          text: prompt,
        },
      );

      let response = Response::Delegated { run, task, thread };

      let commit = Commit {
        enqueue: add.into_iter().chain(queued.enqueue).collect(),
        ..Commit::new()
      }
      .event(Event::ThreadCreated {
        id: thread,
        parent: Some(parent),
        pending: isolated,
        project: current.project,
        title: title.clone(),
        worktree,
      })
      .events(mode.map(|option| Event::ThreadConfigured {
        id: thread,
        option: option.id.clone(),
        value: option.current.clone(),
      }))
      .events(queued.events)
      .event(Event::TaskCreated {
        child: thread,
        id: task,
        parent,
        parent_run: state.running(parent).map(|(id, _)| id),
        run,
        title,
      })
      .receipt(command, &response);

      Ok((response, commit))
    })
  }

  pub fn delete_automation(&self, id: AutomationId) -> Result {
    self.append(Event::AutomationDeleted { id })
  }

  pub async fn delete_thread(
    &self,
    command: CommandId,
    id: ThreadId,
  ) -> Result {
    let thread = self.thread(id)?;

    ensure! {
      self.active(id).is_none(),
      error::ThreadRunning { id },
    }

    let root = self.project(thread.project)?.root;

    self
      .end_threads(
        |_| vec![id],
        |_, _| Commit {
          enqueue: vec![Self::enqueue(
            command,
            &Effect::DeleteWorktree {
              root: root.clone(),
              thread: id,
              worktree: thread.worktree.clone(),
            },
          )],
          events: vec![Event::ThreadDeleted { id }],
          ..Commit::default()
        },
      )
      .await
  }

  async fn deliver(
    &self,
    command: CommandId,
    thread: ThreadId,
    harness: HarnessName,
    prompt: Prompt,
  ) -> Result<RunId> {
    let active = prompt.steer.then(|| self.active(thread)).flatten();

    let declining = prompt.origin.is_user() && !prompt.steer;

    let run = self.queue(command, thread, harness, prompt)?;

    if let Some(active) = active {
      self.steer(active, run).await;
    }

    if declining && let Some(session) = self.live(thread) {
      self.decline(session).await;
    }

    Ok(run)
  }

  fn depth(state: &State, thread: ThreadId) -> usize {
    std::iter::successors(Some(thread), |thread| {
      state.threads().get(thread).and_then(|thread| thread.parent)
    })
    .count()
      - 1
  }

  pub async fn diff(
    &self,
    thread: ThreadId,
    options: &DiffOptions,
  ) -> Result<Vec<FileDiff>> {
    let Some((worktree, base, snapshot)) = self.diff_worktree(thread).await?
    else {
      return Ok(Vec::new());
    };

    let base = match (options.scope, &options.base) {
      (DiffScope::Changes, Some(base)) => {
        Repository::merge_base(&worktree, base).await?
      }
      (DiffScope::Changes, None) => base,
      (DiffScope::Turn { run }, _) => {
        let (start, end) = self.turn(thread, run)?;

        return Repository::compare(
          &worktree,
          &start,
          &end,
          options.ignore_whitespace,
        )
        .await;
      }
      (DiffScope::Uncommitted, _) => "HEAD".into(),
    };

    Repository::compare(
      &worktree,
      &base,
      &snapshot.tree,
      options.ignore_whitespace,
    )
    .await
  }

  async fn diff_worktree(
    &self,
    thread: ThreadId,
  ) -> Result<Option<(Utf8PathBuf, String, Snapshot)>> {
    let _diffing = self.0.diffing.lock().await;

    let worktree = self.thread(thread)?.worktree;

    let base = self
      .0
      .state
      .borrow()
      .threads()
      .values()
      .filter(|thread| thread.worktree == worktree)
      .find_map(|thread| thread.base.clone());

    if !worktree.exists() {
      return Ok(None);
    }

    let branch = if base.is_some() {
      Repository::branch(&worktree).await?
    } else {
      None
    };

    let remote = Repository::open(&worktree).await?.remote().await?;

    let base = base.unwrap_or_else(|| "HEAD".into());

    let snapshot = Repository::snapshot(&worktree, &base).await?;

    self.decide(|state| {
      let events = state
        .threads()
        .iter()
        .filter(|(_, thread)| {
          thread.worktree == worktree && thread.state == ThreadState::Open
        })
        .flat_map(|(id, thread)| {
          let branched = (thread.branch != branch || thread.remote != remote)
            .then(|| Event::WorktreeBranched {
              branch: branch.clone(),
              remote: remote.clone(),
              thread: *id,
            });

          let changed = (thread.changes != snapshot.changes
            || thread.uncommitted != snapshot.dirty)
            .then(|| Event::WorktreeChanged {
              files: snapshot.changes.clone(),
              thread: *id,
              uncommitted: snapshot.dirty,
            });

          branched.into_iter().chain(changed)
        });

      Ok(((), Commit::new().events(events)))
    })?;

    Ok(Some((worktree, base, snapshot)))
  }

  async fn discard(
    &self,
    repository: &Repository,
    thread: ThreadId,
    worktree: &Utf8Path,
    keep: Keep,
  ) -> Result<Option<&'static str>> {
    let lease = self.decide(|state| {
      let lease = if Self::shared(state, thread, worktree) {
        None
      } else {
        self.0.worktrees.lease(worktree)
      };

      Ok((lease, Commit::new()))
    })?;

    match lease {
      Some(lease) => self.0.worktrees.discard(repository, &lease, keep).await,
      None => Ok(Some("another open thread")),
    }
  }

  async fn dispatch(
    &self,
    command: CommandId,
    request: Command,
  ) -> Result<Response> {
    match request {
      Command::ArchiveThread { archived, thread } => {
        self.archive_thread(thread, archived)?;
        Ok(Response::Done)
      }
      Command::Cancel { run } => {
        self.cancel(run).await?;
        Ok(Response::Done)
      }
      Command::Cleanup => Ok(Response::CleanupStarted {
        cleanup: self.clean(command).await?,
      }),
      Command::CloseThread { thread } => {
        self.close_thread(command, thread).await?;
        Ok(Response::Done)
      }
      Command::Commit {
        message,
        publish,
        thread,
      } => {
        self.commit_changes(command, thread, message.as_deref(), publish)?;
        Ok(Response::Done)
      }
      Command::Configure {
        option,
        thread,
        value,
      } => {
        self.configure(thread, option, value).await?;
        Ok(Response::Done)
      }
      Command::Branches { project } => {
        let (branches, current) =
          Repository::open(&self.project(project)?.root)
            .await?
            .branches()
            .await?;
        Ok(Response::Branches { branches, current })
      }
      Command::ConfigureSettings { changes } => {
        self.configure_settings(changes)?;
        Ok(Response::Done)
      }
      Command::CreateAutomation { spec, thread } => {
        Ok(Response::AutomationCreated {
          automation: self.create_automation(command, spec, thread)?,
        })
      }
      Command::CreateThread {
        base,
        project,
        title,
      } => Ok(Response::ThreadCreated {
        thread: self
          .create_thread(command, project, &title, base.as_deref())
          .await?,
      }),
      Command::Delegate {
        harness,
        parent,
        prompt,
        title,
        workspace,
      } => self.delegate(
        command,
        Delegation {
          harness,
          parent,
          prompt,
          title,
          workspace,
        },
      ),
      Command::DeleteAutomation { automation } => {
        self.delete_automation(automation)?;
        Ok(Response::Done)
      }
      Command::DeleteThread { thread } => {
        self.delete_thread(command, thread).await?;
        Ok(Response::Done)
      }
      Command::Diff { options, thread } => Ok(Response::Diff {
        files: self.diff(thread, &options).await?,
      }),
      Command::EndSession { session } => {
        self.end_session(session).await?;
        Ok(Response::Done)
      }
      Command::Files { project, thread } => {
        let root = match thread {
          Some(thread) => self.thread(thread)?.worktree,
          None => self.project(project)?.root,
        };

        Ok(Response::Files {
          files: Repository::open(&root).await?.files().await?,
        })
      }
      Command::ForkThread { run, thread } => Ok(Response::ThreadCreated {
        thread: self.fork_thread(command, thread, run).await?,
      }),
      Command::Harnesses => Ok(Response::Harnesses {
        harnesses: self.0.harnesses.builtins(),
      }),
      Command::Machine => Ok(Response::Machine {
        machine: self.0.monitor.sample(&self.0.data).await?,
      }),
      Command::Message {
        from,
        interrupt,
        text,
        thread,
      } => Ok(Response::RunQueued {
        run: self.message(command, from, thread, text, interrupt).await?,
      }),
      Command::OpenAutomation { automation } => {
        Ok(Response::AutomationOpened {
          thread: self.open_automation(command, automation)?,
        })
      }
      Command::OpenProject { root } => Ok(Response::ProjectOpened {
        project: self.open_project(&root).await?,
      }),
      Command::OpenScratch => Ok(Response::ProjectOpened {
        project: self.open_scratch().await?,
      }),
      Command::PauseAutomation { automation, paused } => {
        self.pause_automation(automation, paused)?;
        Ok(Response::Done)
      }
      Command::PinThread { pinned, thread } => {
        self.pin_thread(thread, pinned)?;
        Ok(Response::Done)
      }
      Command::Probe { harness } => {
        self.reprobe(harness.as_ref())?;
        Ok(Response::Done)
      }
      Command::RemoveProject { force, project } => {
        self.remove_project(command, project, force).await?;
        Ok(Response::Done)
      }
      Command::RenameThread { thread, title } => {
        self.rename_thread(thread, &title)?;
        Ok(Response::Done)
      }
      Command::ReopenThread { thread } => {
        self.reopen_thread(command, thread)?;
        Ok(Response::Done)
      }
      Command::Resolve { approval, response } => {
        self.resolve(approval, response).await?;
        Ok(Response::Done)
      }
      Command::Resume { thread } => {
        self.resume(command, thread)?;
        Ok(Response::Done)
      }
      Command::Rewind { files, run } => {
        self.rewind(command, run, files).await?;
        Ok(Response::Done)
      }
      Command::RunAutomation { automation } => {
        let (thread, run) = self.run_automation(command, automation)?;
        Ok(Response::AutomationTriggered { run, thread })
      }
      Command::Send {
        attachments,
        harness,
        interrupt,
        text,
        thread,
      } => Ok(Response::RunQueued {
        run: self
          .send(
            command,
            thread,
            self.harness_of(thread, harness)?,
            text.to_string(),
            attachments,
            interrupt,
          )
          .await?,
      }),
      Command::ViewThread { run, thread } => {
        self.view_thread(run, thread)?;
        Ok(Response::Done)
      }
      Command::SignIn { harness, method } => {
        self.sign_in(&harness, &method)?;
        Ok(Response::Done)
      }
      Command::SnoozeThread { thread, until } => {
        self.snooze_thread(thread, until)?;
        Ok(Response::Done)
      }
      Command::Stop { run } => {
        self.stop(run).await?;
        Ok(Response::Done)
      }
      Command::UpdateAutomation { automation, spec } => {
        self.update_automation(automation, spec)?;
        Ok(Response::Done)
      }
    }
  }

  fn due(
    state: &State,
    id: AutomationId,
    due: Timestamp,
  ) -> Option<&Automation> {
    state
      .automations()
      .get(&id)
      .filter(|automation| !automation.paused && automation.next == Some(due))
  }

  async fn effect(&self, effect: &Effect) -> Result<Vec<Event>> {
    let id = effect.thread();

    if let Effect::CleanWorktree { cleanup, path, .. } = effect {
      return self.clean_worktree(*cleanup, id, path).await;
    }

    if let Effect::DeleteWorktree { root, worktree, .. } = effect {
      let repository = Repository::open(root).await?;

      self.remove_worktree(&repository, id, worktree).await?;

      Worktrees::forget(&repository, id).await?;

      return Ok(Vec::new());
    }

    let Ok(thread) = self.thread(id) else {
      return Ok(Vec::new());
    };

    match effect {
      Effect::AddWorktree {
        base, checkpoint, ..
      } => {
        self
          .add_worktree(id, &thread, base.as_deref(), checkpoint.as_deref())
          .await
      }
      Effect::CleanWorktree { .. } | Effect::DeleteWorktree { .. } => {
        Ok(Vec::new())
      }
      Effect::CloseThread { .. } => {
        self.idle(id).await;

        if self
          .thread(id)
          .is_ok_and(|thread| thread.state == ThreadState::Open)
        {
          self.close_thread(CommandId::generate(), id).await?;
        }

        Ok(Vec::new())
      }
      Effect::Commit {
        message, publish, ..
      } => {
        self
          .commit_worktree(id, &thread, message.as_deref(), *publish)
          .await
      }
      Effect::RemoveWorktree { .. } => {
        let repository =
          Repository::open(&self.project(thread.project)?.root).await?;

        self
          .remove_worktree(&repository, id, &thread.worktree)
          .await?;

        Ok(Vec::new())
      }
      Effect::Rewind { checkpoint, .. } => {
        for session in self.running_sessions(id) {
          self.end(session).await;
        }

        if let Some(checkpoint) = checkpoint {
          self.ensure_worktree(id).await?;

          Repository::restore(&self.lease(id).await?, checkpoint).await?;

          self.diff_worktree(id).await?;
        }

        Ok(Vec::new())
      }
      Effect::StartTurn { harness, .. } => {
        Ok(self.start_turn(id, harness).await)
      }
      Effect::Summarize { run, .. } => {
        self.summarize(*run).await.inspect_err(|error| {
          eprintln!(
            "error: failed to summarize run `{run}`: {}",
            ErrorChain(&error)
          );
        })
      }
      Effect::Title { harness, run, .. } => {
        self.title(id, harness, *run).await.inspect_err(|error| {
          eprintln!(
            "error: failed to title thread `{id}`: {}",
            ErrorChain(&error)
          );
        })
      }
    }
  }

  async fn end(&self, id: SessionId) {
    if let Some(session) = self.0.sessions.remove(id) {
      session.close().await;
    }

    self
      .state()
      .wait_for(|state| {
        state
          .sessions()
          .get(&id)
          .is_none_or(|session| session.state == SessionState::Ended)
      })
      .await
      .ok();
  }

  pub async fn end_session(&self, id: SessionId) -> Result {
    ensure! {
      self.0.sessions.contains(id),
      error::SessionNotLive { id },
    }

    self.end(id).await;

    Ok(())
  }

  async fn end_threads(
    &self,
    threads: impl Fn(&State) -> Vec<ThreadId>,
    build: impl Fn(&State, &[ThreadId]) -> Commit,
  ) -> Result {
    loop {
      let mut running = Vec::new();

      self.decide(|state| {
        let threads = threads(state);

        running.extend(
          threads
            .iter()
            .flat_map(|thread| state.live_sessions(*thread))
            .map(|(id, _)| id),
        );

        let commit = if running.is_empty() {
          build(state, &threads)
        } else {
          Commit::new()
        };

        let queued = threads
          .iter()
          .flat_map(|thread| Self::cancel_queue(state, *thread))
          .collect::<Vec<Event>>();

        Ok((
          (),
          Commit {
            events: [queued, commit.events].concat(),
            ..commit
          },
        ))
      })?;

      if running.is_empty() {
        return Ok(());
      }

      for session in running {
        self.end(session).await;
      }
    }
  }

  async fn end_turn(&self, session: SessionId, run: RunId) {
    self.expire(session);

    self.flush(run);

    self.0.streams.finish(run);

    if let Err(error) = self.checkpoint_end(run).await {
      eprintln!(
        "error: failed to checkpoint the end of run `{run}`: {}",
        ErrorChain(&error)
      );
    }
  }

  fn enqueue(command: CommandId, effect: &Effect) -> Enqueue {
    Enqueue {
      command,
      effect: serde_json::to_string(effect).unwrap(),
      thread: effect.lane(),
    }
  }

  async fn ensure_worktree(&self, id: ThreadId) -> Result<Thread> {
    let thread = self.thread(id)?;

    match thread.worktree_state {
      WorktreeState::Failed { .. } | WorktreeState::Ready => {}
      WorktreeState::Adding
      | WorktreeState::Removed
      | WorktreeState::Setup { .. } => {
        let events = self
          .add_worktree(id, &thread, thread.base.as_deref(), None)
          .await?;

        self.decide(|_| Ok(((), Commit::new().events(events))))?;
      }
    }

    let thread = self.thread(id)?;

    if let WorktreeState::Failed { message } = thread.worktree_state {
      return error::WorktreeFailed { id, message }.fail();
    }

    Ok(thread)
  }

  async fn evaluate(&self, id: ThreadId, path: &Utf8Path) -> Result<Verdict> {
    let (rules, thread, busy, shared, activity) = {
      let state = self.0.state.borrow();

      let thread = state.threads().get(&id).cloned();

      (
        state
          .settings()
          .rules(thread.as_ref().map(|thread| thread.project)),
        thread,
        state.active(id) || state.live_sessions(id).next().is_some(),
        state
          .threads()
          .iter()
          .any(|(other, found)| *other != id && found.worktree == path),
        state.active_at(id).map(Timestamp::from),
      )
    };

    let Some(rules) = rules else {
      return Ok(Verdict::Skip);
    };

    let Some(thread) = thread else {
      if !path.join(".git").is_file() {
        return Ok(Verdict::Skip);
      }

      return Ok(match Worktrees::unsaved(path, rules.keep).await? {
        Some(local) => Verdict::Keep {
          reason: format!("has {local}"),
        },
        None => Verdict::Remove {
          branch: None,
          keep: rules.keep,
        },
      });
    };

    if shared || thread.worktree_state.pending() {
      return Ok(Verdict::Skip);
    }

    let exists = path.exists();

    let repository =
      Repository::open(&self.project(thread.project)?.root).await?;

    let default = repository.default_branch().await?;

    let branch = thread.branch;

    let merged = match &branch {
      Some(branch) if rules.merged => {
        repository.merged(&default, branch).await?
          && (thread.state == ThreadState::Closed
            || thread.archived
            || thread.base.as_deref()
              != Some(repository.resolve(branch).await?.as_str()))
      }
      _ => false,
    };

    let inactive = exists
      && rules
        .inactive
        .zip(activity)
        .is_some_and(|(days, activity)| {
          Timestamp::now().saturating_duration_since(activity)
            >= Duration::from_hours(days * 24)
        });

    let unchanged = exists
      && rules.unchanged
      && (thread.state == ThreadState::Closed || thread.archived)
      && repository
        .ahead(&default, &Repository::head(path).await?)
        .await?
        == 0;

    if !merged && !inactive && !unchanged {
      return Ok(Verdict::Skip);
    }

    if busy {
      return Ok(Verdict::Keep {
        reason: "thread is running or has pending work".into(),
      });
    }

    if let Some(local) = Worktrees::unsaved(path, rules.keep).await? {
      return Ok(Verdict::Keep {
        reason: format!("has {local}"),
      });
    }

    Ok(Verdict::Remove {
      branch: branch.filter(|branch| merged && Worktrees::owns(branch)),
      keep: rules.keep,
    })
  }

  pub async fn execute(
    &self,
    request: Option<CommandId>,
    command: Command,
  ) -> Result<Response> {
    let Some(request) = request else {
      return self.dispatch(CommandId::generate(), command).await;
    };

    if let Some(response) = self.receipt(request)? {
      return Ok(response);
    }

    let result = self.dispatch(request, command).await;

    if matches!(
      result,
      Err(Error::Storage {
        source: mikage_storage::Error::Duplicate { .. },
        ..
      })
    ) && let Some(response) = self.receipt(request)?
    {
      return Ok(response);
    }

    debug_assert!(result.is_err() || self.receipt(request)?.is_some());

    result
  }

  fn expire(&self, session: SessionId) {
    let approvals = self
      .0
      .state
      .borrow()
      .pending_approvals()
      .filter(|(_, approval)| approval.session == session)
      .map(|(id, _)| id)
      .collect::<Vec<ApprovalId>>();

    for id in approvals {
      self.record(&Event::ApprovalExpired {
        id,
        reason: "turn ended".into(),
      });
    }
  }

  fn fail(&self, failure: Failure) {
    self.0.failed.send_if_modified(|failed| {
      let first = failed.is_none();
      failed.get_or_insert(failure);
      first
    });
  }

  pub async fn failed(&self) -> Failure {
    let failed = self
      .0
      .failed
      .subscribe()
      .wait_for(Option::is_some)
      .await
      .ok()
      .and_then(|failed| *failed);

    match failed {
      Some(failure) => failure,
      None => std::future::pending().await,
    }
  }

  fn finish_task(
    state: &State,
    id: TaskId,
    waiting: &[TaskId],
  ) -> Option<Commit> {
    let task = state
      .tasks()
      .get(&id)
      .filter(|task| task.outcome.is_none())?;

    let (_, run) = state.task_run(task)?;

    let outcome = match &run.state {
      RunState::Cancelled
      | RunState::Completed {
        stop_reason: StopReason::Cancelled,
      } => TaskOutcome::Cancelled,
      RunState::Completed { .. } => TaskOutcome::Completed {
        result: Self::answer(run),
      },
      RunState::Failed { message } => TaskOutcome::Failed {
        message: message.clone(),
      },
      RunState::Queued | RunState::Running => return None,
    };

    let harness = state
      .threads()
      .get(&task.parent)
      .filter(|parent| {
        !task.acknowledged
          && !waiting.contains(&id)
          && parent.state == ThreadState::Open
      })
      .and_then(|parent| parent.harness.clone());

    let (wake, commit) = harness.map_or_else(
      || (None, Commit::new()),
      |harness| {
        let (run, commit) = Self::queued(
          CommandId::derive(&[&id.to_string(), "wake"]),
          task.parent,
          harness,
          Prompt {
            attachments: Vec::new(),
            origin: Origin::Task { task: id },
            steer: false,
            text: Self::report(id, task, &outcome),
          },
        );

        (Some(run), commit)
      },
    );

    Some(commit.event(Event::TaskEnded {
      id,
      state: outcome,
      wake,
    }))
  }

  fn finish_tasks(&self) {
    let waiting = self.0.waiting.lock().unwrap();

    let running = self
      .0
      .state
      .borrow()
      .tasks()
      .iter()
      .filter(|(_, task)| task.outcome.is_none())
      .map(|(id, _)| *id)
      .collect::<Vec<TaskId>>();

    for id in running {
      if let Err(error) = self.decide(|state| {
        Ok((
          (),
          Self::finish_task(state, id, &waiting).unwrap_or_default(),
        ))
      }) {
        eprintln!(
          "error: failed to finish task `{id}`: {}",
          ErrorChain(&error)
        );
      }
    }
  }

  fn finished(run: RunId, outcome: TurnOutcome) -> Event {
    match outcome {
      TurnOutcome::Completed { stop_reason } => Event::RunCompleted {
        id: run,
        stop_reason,
        transcript: Transcript::default(),
      },
      TurnOutcome::Failed { message } => Event::RunFailed {
        id: run,
        message,
        transcript: Transcript::default(),
      },
    }
  }

  fn fire(
    &self,
    state: &State,
    command: CommandId,
    id: AutomationId,
    due: Option<Timestamp>,
    now: Timestamp,
  ) -> Result<((ThreadId, RunId), Commit)> {
    let automation = Self::automation(state, id)?;

    let AutomationSpec {
      harness,
      prompt,
      schedule,
      ..
    } = &automation.spec;

    let next = match due {
      Some(due) => schedule.advance(due, now, &Local),
      None if automation.paused => None,
      None => schedule.next(now, &Local),
    };

    let home = state.home(automation);

    self.admit(state, &automation.spec, home)?;

    let (thread, commit) = home.map_or_else(
      || self.adopt(command, id, &automation.spec),
      |thread| (thread, Commit::new()),
    );

    let (run, queued) = Self::queued(
      command,
      thread,
      harness.clone(),
      Prompt {
        attachments: Vec::new(),
        origin: Origin::Automation { automation: id },
        steer: false,
        text: prompt.clone(),
      },
    );

    let commit = Commit {
      enqueue: [commit.enqueue, queued.enqueue].concat(),
      events: [commit.events, queued.events].concat(),
      ..Commit::new()
    }
    .event(Event::AutomationTriggered {
      id,
      next,
      run,
      thread,
    })
    .receipt(command, &Response::AutomationTriggered { run, thread });

    Ok(((thread, run), commit))
  }

  fn flush(&self, run: RunId) {
    let flushed = self.0.streams.flush(run, |events| {
      self.decide(|_| Ok(((), Commit::new().events(events))))
    });

    match flushed {
      Err(error) => {
        eprintln!("error: failed to flush run `{run}`: {}", ErrorChain(&error));
      }
      Ok(false) => {}
      Ok(true) => self.queue_summaries(run),
    }
  }

  pub async fn fork_thread(
    &self,
    command: CommandId,
    thread: ThreadId,
    run: Option<RunId>,
  ) -> Result<ThreadId> {
    let source = self.thread(thread)?;

    let (run, checkpoint) = Self::forking(&self.0.state.borrow(), thread, run)?;

    let base = match &checkpoint {
      Some(checkpoint) => {
        Repository::open(&self.project(source.project)?.root)
          .await?
          .resolve(&format!("{checkpoint}^"))
          .await?
      }
      None => Repository::head(&source.worktree).await?,
    };

    let id = ThreadId::generate();

    self.decide(|state| {
      Self::forking(state, thread, Some(run))?;

      let effect = Effect::AddWorktree {
        base: Some(base),
        checkpoint,
        thread: id,
      };

      Ok((
        id,
        Commit::new()
          .enqueue(command, id, &effect)
          .event(Event::ThreadCreated {
            id,
            parent: None,
            pending: true,
            project: source.project,
            title: format!("{} fork", source.title),
            worktree: self.0.worktrees.path(id),
          })
          .event(Event::ThreadForked { id, run })
          .receipt(command, &Response::ThreadCreated { thread: id }),
      ))
    })
  }

  fn forking(
    state: &State,
    thread: ThreadId,
    run: Option<RunId>,
  ) -> Result<(RunId, Option<String>)> {
    let id = match run {
      Some(run) => run,
      None => state
        .forkable(thread)
        .context(error::NothingToFork { id: thread })?,
    };

    let run = state
      .runs()
      .get(&id)
      .filter(|run| run.thread == thread)
      .context(error::RunNotFound { id })?;

    ensure!(!run.rewound, error::RunRewound { id });

    Ok((id, run.end.clone()))
  }

  fn harness(&self, name: &HarnessName) -> Result<Harness> {
    let harness = self
      .harnesses()
      .into_iter()
      .find(|candidate| candidate.name == *name)
      .context(error::HarnessNotFound { name: name.clone() })?;

    ensure! {
      harness.enabled,
      error::HarnessDisabled { name: name.clone() },
    }

    Ok(harness)
  }

  pub fn harness_infos(&self) -> Vec<HarnessInfo> {
    self.0.harnesses.infos(self.0.state.borrow().settings())
  }

  fn harness_of(
    &self,
    thread: ThreadId,
    harness: Option<HarnessName>,
  ) -> Result<HarnessName> {
    if let Some(harness) = harness {
      return Ok(harness);
    }

    let Thread {
      harness, project, ..
    } = self.thread(thread)?;

    Ok(harness.unwrap_or_else(|| {
      self.0.state.borrow().settings().harness(Some(project))
    }))
  }

  pub fn harnesses(&self) -> Vec<Harness> {
    self.0.harnesses.all(self.0.state.borrow().settings())
  }

  fn history(state: &State, thread: ThreadId) -> Option<String> {
    let turns = state
      .conversation(thread)
      .into_iter()
      .map(|(_, run)| run)
      .filter(|run| {
        matches!(
          run.state,
          RunState::Completed { .. } | RunState::Failed { .. }
        )
      })
      .map(|run| HandoffTurn {
        messages: run
          .transcript
          .items()
          .iter()
          .filter_map(|item| match item {
            Item::Message { text } => Some(text.as_str()),
            Item::Plan { .. }
            | Item::Thought { .. }
            | Item::ToolCall { .. } => None,
          })
          .collect(),
        prompt: if run.origin == Origin::Harness {
          ""
        } else {
          &run.prompt
        },
      })
      .collect::<Vec<HandoffTurn>>();

    if turns.is_empty() {
      return None;
    }

    Some(Handoff { turns }.render())
  }

  async fn idle(&self, thread: ThreadId) {
    self
      .0
      .state
      .subscribe()
      .wait_for(|state| state.running(thread).is_none())
      .await
      .ok();
  }

  async fn inspect(&self, harness: &Harness) -> Probe {
    let probe = self.0.driver.probe(harness).await;

    Probe {
      support: harness.versions.support(probe.version.as_deref()),
      ..probe
    }
  }

  fn keep(&self, task: impl Future<Output = ()> + Send + 'static) {
    let orchestrator = self.clone();

    let task = tokio::spawn(task);

    tokio::spawn(async move {
      task.await.ok();
      orchestrator.fail(Failure::Internal);
    });
  }

  async fn lease(&self, id: ThreadId) -> Result<Lease> {
    loop {
      self.idle(id).await;

      let (worktree, lease) = self.decide(|state| {
        let worktree = &state
          .threads()
          .get(&id)
          .context(error::ThreadNotFound { id })?
          .worktree;

        ensure! {
          !state.worktree_busy(id),
          error::WorktreeShared { id },
        }

        let lease = if state.running(id).is_some() {
          None
        } else {
          self.0.worktrees.lease(worktree)
        };

        Ok(((worktree.clone(), lease), Commit::new()))
      })?;

      if let Some(lease) = lease {
        return Ok(lease);
      }

      self.0.worktrees.released(&worktree).await;
    }
  }

  fn live(&self, thread: ThreadId) -> Option<SessionId> {
    self
      .running_sessions(thread)
      .into_iter()
      .find(|id| self.0.sessions.contains(*id))
  }

  fn lock(state: &State, thread: ThreadId, harness: &HarnessName) -> Result {
    let current = state
      .threads()
      .get(&thread)
      .context(error::ThreadNotFound { id: thread })?;

    if let Some(locked) = &current.harness
      && locked != harness
    {
      return error::HarnessLocked {
        harness: locked.clone(),
        thread,
      }
      .fail();
    }

    Ok(())
  }

  pub async fn message(
    &self,
    command: CommandId,
    from: ThreadId,
    thread: ThreadId,
    text: String,
    interrupt: bool,
  ) -> Result<RunId> {
    let harness = self
      .thread(thread)?
      .harness
      .context(error::ThreadNoHarness { id: thread })?;

    self
      .deliver(
        command,
        thread,
        harness,
        Prompt {
          attachments: Vec::new(),
          origin: Origin::Agent { thread: from },
          steer: interrupt,
          text,
        },
      )
      .await
  }

  pub fn open(
    data: &Utf8Path,
    driver: impl Driver,
    builtins: Vec<Harness>,
    timing: Timing,
  ) -> Result<Self> {
    let logs = data.join(Self::LOGS);

    std::fs::create_dir_all(&logs)
      .context(error::DataDirectory { path: &logs })?;

    let harnesses = Harnesses::load(data, builtins)?;

    let mut store = Store::open(&data.join(Self::DATABASE))?;

    Self::recover(&mut store)?;

    let (state, _) = watch::channel(store.state().clone());

    let (notices, _) = broadcast::channel(Self::NOTICE_CAPACITY);

    let orchestrator = Self(Arc::new(Inner {
      cleaning: tokio::sync::Mutex::default(),
      data: data.into(),
      diffing: tokio::sync::Mutex::default(),
      driver: Box::new(driver),
      failed: watch::Sender::default(),
      #[cfg(test)]
      fuse: u64::MAX.into(),
      gh: Mutex::new("gh".into()),
      harnesses,
      monitor: Monitor::default(),
      notices: notices.clone(),
      notify: Notify::new(),
      rewinding: Mutex::default(),
      schedule: Notify::new(),
      sessions: Sessions::default(),
      state,
      store: Mutex::new(store),
      streams: Streams::new(notices),
      summarizing: Mutex::default(),
      timing,
      tools: OnceLock::new(),
      waiting: Mutex::default(),
      worktrees: Worktrees::new(data),
    }));

    orchestrator.keep(orchestrator.clone().work());

    orchestrator.keep(orchestrator.clone().react());

    orchestrator.keep(orchestrator.clone().schedule());

    orchestrator.keep(orchestrator.clone().sweep());

    Ok(orchestrator)
  }

  pub fn open_automation(
    &self,
    command: CommandId,
    id: AutomationId,
  ) -> Result<ThreadId> {
    self.decide(|state| {
      let automation = Self::automation(state, id)?;

      if let Some(thread) = state.home(automation) {
        return Ok((thread, Commit::new()));
      }

      let (thread, commit) = self.adopt(command, id, &automation.spec);

      Ok((
        thread,
        commit.receipt(command, &Response::AutomationOpened { thread }),
      ))
    })
  }

  pub async fn open_project(&self, root: &Utf8Path) -> Result<ProjectId> {
    let repository = Repository::discover(root).await?;

    let root = repository.root();

    let existing = |state: &State| {
      state
        .projects()
        .iter()
        .find(|(_, project)| project.root == root)
        .map(|(id, _)| *id)
    };

    if let Some(id) = existing(&self.0.state.borrow()) {
      return Ok(id);
    }

    ensure! {
      Repository::head(root).await.is_ok(),
      error::RepositoryEmpty { path: root },
    }

    self.decide(|state| {
      if let Some(id) = existing(state) {
        return Ok((id, Commit::new()));
      }

      let id = ProjectId::generate();

      Ok((
        id,
        Commit::new().event(Event::ProjectCreated {
          id,
          name: root.file_name().unwrap_or(root.as_str()).into(),
          root: root.into(),
        }),
      ))
    })
  }

  pub async fn open_scratch(&self) -> Result<ProjectId> {
    if let Some(id) = self.0.state.borrow().scratch() {
      return Ok(id);
    }

    let root = self.0.data.join(Self::SCRATCH);

    Repository::init(&root).await?;

    self.decide(|state| {
      if let Some(id) = state.scratch() {
        return Ok((id, Commit::new()));
      }

      let id = ProjectId::generate();

      Ok((id, Commit::new().event(Event::ScratchCreated { id, root })))
    })
  }

  pub fn pause_automation(&self, id: AutomationId, paused: bool) -> Result {
    if paused {
      return self.append(Event::AutomationPaused { id });
    }

    self.decide(|state| {
      let next = Self::upcoming(&Self::automation(state, id)?.spec.schedule)?;

      Ok((
        (),
        Commit::new().event(Event::AutomationResumed { id, next }),
      ))
    })?;

    self.0.schedule.notify_one();

    Ok(())
  }

  async fn perform(self, claim: Claim) {
    let effect = serde_json::from_str::<Effect>(&claim.effect);

    let outcome = match &effect {
      Ok(effect) => {
        let (orchestrator, effect) = (self.clone(), effect.clone());

        tokio::spawn(async move { orchestrator.effect(&effect).await })
          .await
          .map_or_else(
            |_| Err("effect panicked".into()),
            |outcome| outcome.map_err(|error| ErrorChain(&error).to_string()),
          )
      }
      Err(error) => Err(ErrorChain(error).to_string()),
    };

    let retry = effect
      .as_ref()
      .is_ok_and(Effect::retryable)
      .then(|| self.0.timing.backoff(claim.attempts))
      .flatten();

    if (outcome.is_ok() || retry.is_none())
      && let Some(sender) =
        self.0.rewinding.lock().unwrap().remove(&claim.command)
    {
      sender.send(outcome.clone().map(|_| ())).ok();
    }

    let result = match (outcome, retry) {
      (Ok(events), _) => self.settle(events, Settle::Done { id: claim.id }),
      (Err(error), Some(delay)) => {
        let orchestrator = self.clone();

        tokio::spawn(async move {
          tokio::time::sleep(delay).await;
          orchestrator.0.notify.notify_one();
        });

        self
          .0
          .store
          .lock()
          .unwrap()
          .retry(&claim.id, &error, Timestamp::now() + delay)
          .map_err(Error::from)
      }
      (Err(error), None) => {
        eprintln!("error: effect `{}` failed: {error}", claim.effect);

        self.settle(
          effect.map_or_else(|_| Vec::new(), |effect| effect.failed(&error)),
          Settle::Failed {
            error,
            id: claim.id,
          },
        )
      }
    };

    if let Err(error) = result {
      eprintln!("error: failed to settle effect: {}", ErrorChain(&error));
    }

    self.0.notify.notify_one();
  }

  fn phase(&self, thread: ThreadId, phase: CommitPhase) -> Result {
    self.append(Event::WorktreeCommitPhase { phase, thread })
  }

  pub fn pin_thread(&self, id: ThreadId, pinned: bool) -> Result {
    self.append(if pinned {
      Event::ThreadPinned { id }
    } else {
      Event::ThreadUnpinned { id }
    })
  }

  pub fn probe(&self) {
    let orchestrator = self.clone();

    tokio::spawn(async move {
      let mut state = orchestrator.state();

      loop {
        let period = state.borrow_and_update().settings().reprobe();

        let changed = async {
          state
            .wait_for(|state| state.settings().reprobe() != period)
            .await
            .is_ok()
        };

        tokio::select! {
          () = tokio::time::sleep(period) => orchestrator.recheck().await,
          changed = changed => {
            if !changed {
              break;
            }
          }
        }
      }
    });

    for harness in self.harnesses() {
      self.refresh_harness(harness);
    }
  }

  fn probe_harness(&self, harness: Harness) {
    let previous = self
      .0
      .state
      .borrow()
      .harnesses()
      .get(&harness.name)
      .cloned();

    self.record(&Event::HarnessProbed {
      harness: harness.name.clone(),
      probe: Probe {
        message: None,
        status: ProbeStatus::Checking,
        ..previous.unwrap_or(Probe {
          account: None,
          auth: Vec::new(),
          message: None,
          options: Vec::new(),
          status: ProbeStatus::Checking,
          support: None,
          version: None,
        })
      },
    });

    let orchestrator = self.clone();

    tokio::spawn(async move {
      let probe = orchestrator.inspect(&harness).await;

      if orchestrator.harnesses().contains(&harness) {
        orchestrator.record(&Event::HarnessProbed {
          harness: harness.name,
          probe,
        });
      }
    });
  }

  fn project(&self, id: ProjectId) -> Result<Project> {
    self
      .0
      .state
      .borrow()
      .projects()
      .get(&id)
      .cloned()
      .context(error::ProjectNotFound { id })
  }

  fn prompts(&self, id: ThreadId) -> String {
    self
      .0
      .state
      .borrow()
      .runs_of(id)
      .filter(|(_, run)| run.origin != Origin::Harness)
      .map(|(_, run)| format!("USER: {}", run.prompt))
      .collect::<Vec<String>>()
      .join("\n\n")
  }

  async fn pull_request(
    &self,
    id: ThreadId,
    thread: &Thread,
    github: &GitHub<'_>,
  ) -> Result<PullRequest> {
    if let Some(pull_request) = github.existing().await? {
      return Ok(pull_request);
    }

    self.phase(id, CommitPhase::Describing)?;

    let base = github.default_branch().await?;

    let (commits, stat, patch) = Repository::summary(
      &thread.worktree,
      thread.base.as_deref().unwrap_or("HEAD"),
    )
    .await?;

    let prompt = PullRequestPrompt {
      base: &base,
      commits: &commits,
      head: thread.branch.as_deref().unwrap_or("HEAD"),
      patch: patch.as_deref(),
      stat: &stat,
      thread: &self.prompts(id),
    }
    .render();

    let content = match self.write(thread, prompt).await {
      Ok(reply) => Reply(&reply).pull_request(),
      Err(error) => {
        eprintln!(
          "error: failed to generate a pull request for thread `{id}`: \
           {}",
          ErrorChain(&error)
        );
        None
      }
    };

    self.phase(id, CommitPhase::Opening)?;

    github.create(content).await
  }

  fn queue(
    &self,
    command: CommandId,
    thread: ThreadId,
    harness: HarnessName,
    prompt: Prompt,
  ) -> Result<RunId> {
    self.harness(&harness)?;

    self.decide(|state| {
      Self::lock(state, thread, &harness)?;

      let reopened = Self::reopened(state, command, thread)?;

      let user = prompt.origin.is_user();

      let resumed = if user && state.threads()[&thread].paused {
        Self::resumed(state, command, thread)?
      } else {
        Commit::new()
      };

      let titled = user && Self::untitled(state, thread, &prompt.text);

      let (run, queued) =
        Self::queued(command, thread, harness.clone(), prompt);

      let title = titled.then(|| {
        Self::enqueue(
          command,
          &Effect::Title {
            harness,
            run,
            thread,
          },
        )
      });

      Ok((
        run,
        Commit {
          enqueue: [reopened.enqueue, resumed.enqueue, queued.enqueue]
            .into_iter()
            .flatten()
            .chain(title)
            .collect(),
          events: [reopened.events, resumed.events, queued.events].concat(),
          receipt: Some(Receipt::new(command, &Response::RunQueued { run })),
          ..Commit::new()
        },
      ))
    })
  }

  fn queue_summaries(&self, id: RunId) {
    let thread = {
      let state = self.0.state.borrow();

      if Self::summarizable(&state, id).is_empty() {
        return;
      }

      state.runs()[&id].thread
    };

    if !self
      .0
      .summarizing
      .lock()
      .unwrap()
      .entry(id)
      .or_default()
      .enqueue()
    {
      return;
    }

    let commit = Commit::new().enqueue(
      CommandId::generate(),
      thread,
      &Effect::Summarize { run: id, thread },
    );

    if let Err(error) = self.decide(|_| Ok(((), commit))) {
      eprintln!(
        "error: failed to queue summaries of run `{id}`: {}",
        ErrorChain(&error)
      );

      self
        .0
        .summarizing
        .lock()
        .unwrap()
        .entry(id)
        .or_default()
        .dequeue();
    }
  }

  fn queued(
    command: CommandId,
    thread: ThreadId,
    harness: HarnessName,
    Prompt {
      attachments,
      origin,
      steer,
      text,
    }: Prompt,
  ) -> (RunId, Commit) {
    let run = RunId::generate();

    (
      run,
      Commit {
        enqueue: vec![Self::enqueue(
          command,
          &Effect::StartTurn {
            harness,
            run,
            thread,
          },
        )],
        events: vec![Event::RunQueued {
          attachments,
          id: run,
          origin,
          prompt: text,
          steer,
          thread,
        }],
        ..Commit::default()
      },
    )
  }

  async fn react(self) {
    let mut state = self.state();

    let mut ended = self
      .0
      .state
      .borrow()
      .runs()
      .iter()
      .filter(|(_, run)| !run.state.is_active())
      .map(|(id, _)| *id)
      .collect::<HashSet<RunId>>();

    loop {
      self.finish_tasks();

      self.refresh(&mut ended);

      if state.changed().await.is_err() {
        break;
      }
    }
  }

  fn receipt(&self, command: CommandId) -> Result<Option<Response>> {
    self
      .0
      .store
      .lock()
      .unwrap()
      .receipt(command)?
      .map(|response| serde_json::from_str(&response))
      .transpose()
      .context(error::ReceiptDeserialize)
  }

  pub async fn recheck(&self) {
    let mut probes = JoinSet::new();

    for harness in self
      .harnesses()
      .into_iter()
      .filter(|harness| harness.enabled)
    {
      let orchestrator = self.clone();

      probes.spawn(async move {
        let probe = orchestrator.inspect(&harness).await;
        (harness, probe)
      });
    }

    while let Some(Ok((harness, probe))) = probes.join_next().await {
      let changed =
        self.0.state.borrow().harnesses().get(&harness.name) != Some(&probe);

      if changed && self.harnesses().contains(&harness) {
        self.record(&Event::HarnessProbed {
          harness: harness.name,
          probe,
        });
      }
    }
  }

  fn record(&self, event: &Event) {
    if let Err(error) = self.append(event.clone()) {
      eprintln!("error: failed to record {event:?}: {}", ErrorChain(&error));
    }
  }

  fn recover(store: &mut Store) -> Result {
    let state = store.state().clone();

    let runs = state
      .runs()
      .iter()
      .filter(|(_, run)| run.state == RunState::Running)
      .map(|(id, _)| Event::RunFailed {
        id: *id,
        message: "server restarted".into(),
        transcript: Transcript::default(),
      });

    let approvals =
      state
        .pending_approvals()
        .map(|(id, _)| Event::ApprovalExpired {
          id,
          reason: "server restarted".into(),
        });

    let sessions = state
      .sessions()
      .iter()
      .filter(|(_, session)| session.state == SessionState::Running)
      .map(|(id, _)| Event::SessionEnded { id: *id });

    let events = approvals.chain(runs).chain(sessions);

    store.commit(Timestamp::now(), Commit::new().events(events), &state)?;

    Ok(())
  }

  fn refresh(&self, ended: &mut HashSet<RunId>) {
    let runs = self
      .0
      .state
      .borrow()
      .runs()
      .iter()
      .filter(|(id, run)| !run.state.is_active() && ended.insert(**id))
      .map(|(id, run)| (*id, run.thread))
      .collect::<Vec<(RunId, ThreadId)>>();

    for (run, _) in &runs {
      self.queue_summaries(*run);
    }

    let threads = runs
      .into_iter()
      .map(|(_, thread)| thread)
      .collect::<BTreeSet<ThreadId>>();

    for thread in threads {
      let orchestrator = self.clone();

      tokio::spawn(async move {
        if let Err(error) = orchestrator.diff_worktree(thread).await {
          eprintln!("failed to diff thread `{thread}`: {}", ErrorChain(&error));
        }
      });
    }
  }

  fn refresh_harness(&self, harness: Harness) {
    if harness.enabled {
      self.probe_harness(harness);
    } else {
      self.record(&Event::HarnessProbed {
        harness: harness.name,
        probe: Probe::new(ProbeStatus::Disabled),
      });
    }
  }

  fn refresh_harnesses(&self, before: &[Harness]) {
    let after = self.harnesses();

    for harness in before {
      let removed =
        !after.iter().any(|candidate| candidate.name == harness.name);

      let probed = self
        .0
        .state
        .borrow()
        .harnesses()
        .contains_key(&harness.name);

      if removed && probed {
        self.record(&Event::HarnessRemoved {
          harness: harness.name.clone(),
        });
      }
    }

    for harness in after {
      if !before.contains(&harness) {
        self.refresh_harness(harness);
      }
    }
  }

  pub async fn remove_project(
    &self,
    command: CommandId,
    id: ProjectId,
    force: bool,
  ) -> Result {
    let root = self.project(id)?.root;

    let threads = |state: &State| {
      state
        .threads()
        .iter()
        .filter(|(_, thread)| thread.project == id)
        .map(|(thread, _)| *thread)
        .collect::<Vec<ThreadId>>()
    };

    let automations = |state: &State| {
      state
        .automations()
        .iter()
        .filter(|(_, automation)| automation.spec.project == id)
        .map(|(automation, _)| Event::AutomationDeleted { id: *automation })
        .collect::<Vec<Event>>()
    };

    {
      let state = self.0.state.borrow();

      let threads = threads(&state);

      ensure! {
        force || threads.is_empty() && automations(&state).is_empty(),
        error::ProjectNotEmpty { id },
      }

      for thread in threads {
        ensure! {
          state.running(thread).is_none(),
          error::ThreadRunning { id: thread },
        }
      }
    }

    self
      .end_threads(threads, |state, threads| Commit {
        enqueue: threads
          .iter()
          .map(|thread| {
            Self::enqueue(
              command,
              &Effect::DeleteWorktree {
                root: root.clone(),
                thread: *thread,
                worktree: state.threads()[thread].worktree.clone(),
              },
            )
          })
          .collect(),
        events: threads
          .iter()
          .map(|thread| Event::ThreadDeleted { id: *thread })
          .chain(automations(state))
          .chain([Event::ProjectRemoved { id }])
          .collect(),
        ..Commit::default()
      })
      .await
  }

  async fn remove_worktree(
    &self,
    repository: &Repository,
    id: ThreadId,
    worktree: &Utf8Path,
  ) -> Result {
    if let Some(unsaved) = self
      .discard(repository, id, worktree, Keep::Uncommitted)
      .await?
    {
      eprintln!(
        "keeping worktree `{worktree}` of thread `{id}`: it has {unsaved}",
      );
    }

    Ok(())
  }

  pub fn rename_thread(&self, id: ThreadId, title: &str) -> Result {
    self.append(Event::ThreadRenamed {
      id,
      title: title.trim().into(),
    })
  }

  pub fn reopen_thread(&self, command: CommandId, id: ThreadId) -> Result {
    self.decide(|state| Ok(((), Self::reopening(state, command, id)?)))
  }

  fn reopened(
    state: &State,
    command: CommandId,
    thread: ThreadId,
  ) -> Result<Commit> {
    if state
      .threads()
      .get(&thread)
      .is_some_and(|thread| thread.state == ThreadState::Open)
    {
      return Ok(Commit::new());
    }

    Self::reopening(state, command, thread)
  }

  fn reopening(
    state: &State,
    command: CommandId,
    thread: ThreadId,
  ) -> Result<Commit> {
    let base = state
      .threads()
      .get(&thread)
      .context(error::ThreadNotFound { id: thread })?
      .base
      .clone();

    Ok(Commit {
      enqueue: vec![Self::enqueue(
        command,
        &Effect::AddWorktree {
          base,
          checkpoint: None,
          thread,
        },
      )],
      events: vec![Event::ThreadReopened { id: thread }],
      ..Commit::default()
    })
  }

  #[cfg(any(test, feature = "fixture"))]
  pub(crate) fn replay(&self) -> (State, State) {
    let store = self.0.store.lock().unwrap();

    let mut replayed = State::default();

    for record in store.records(0).unwrap() {
      replayed.apply(&record.event).unwrap();
    }

    let live = self.0.state.borrow().clone();

    assert_eq!(
      store.state(),
      &live,
      "the published state diverged from the store"
    );

    (live, replayed)
  }

  fn report(id: TaskId, task: &Task, outcome: &TaskOutcome) -> String {
    format!(
      "<task_result task=\"{id}\" thread=\"{}\" title=\"{}\" status=\"{}\">\n{}\n</task_result>",
      task.child,
      task.title,
      outcome.name(),
      outcome.text().unwrap_or_default(),
    )
  }

  pub fn reprobe(&self, harness: Option<&HarnessName>) -> Result {
    match harness {
      Some(harness) => self.probe_harness(self.harness(harness)?),
      None => {
        for harness in self
          .harnesses()
          .into_iter()
          .filter(|harness| harness.enabled)
        {
          self.probe_harness(harness);
        }
      }
    }

    Ok(())
  }

  pub async fn resolve(
    &self,
    id: ApprovalId,
    response: ApprovalResponse,
  ) -> Result {
    let session = self
      .0
      .state
      .borrow()
      .approvals()
      .get(&id)
      .map(|approval| approval.session);

    self.append(Event::ApprovalResolved {
      id,
      response: response.clone(),
    })?;

    let session = session
      .and_then(|session| self.session(session).ok())
      .context(error::ApprovalNotLive { id })?;

    session.respond(id, response).await?;

    Ok(())
  }

  async fn restore_choices(
    &self,
    id: SessionId,
    thread: ThreadId,
    mut options: Vec<ConfigOption>,
  ) -> Result {
    let session = self.session(id)?;

    let mut choices = self
      .thread(thread)?
      .config
      .into_keys()
      .collect::<Vec<String>>();

    choices.sort_by_key(|choice| {
      !options.iter().any(|option| {
        option.id == *choice && option.category == Some(Category::Model)
      })
    });

    for choice in choices {
      let Some(value) = self.thread(thread)?.config.remove(&choice) else {
        continue;
      };

      let Some((mode, value)) = options
        .iter()
        .find(|option| option.id == choice)
        .and_then(|option| {
          option
            .ceiling(&value)
            .filter(|value| *value != option.current)
            .map(|value| {
              (option.category == Some(Category::Mode), value.to_owned())
            })
        })
      else {
        continue;
      };

      match session.configure(choice, value).await {
        Err(error) if mode => return Err(error.into()),
        Err(error) => {
          eprintln!(
            "error: failed to restore a choice of thread `{thread}`: {}",
            ErrorChain(&error)
          );
        }
        Ok(configured) => {
          self.append(Event::SessionConfigured {
            id,
            options: configured.clone(),
          })?;

          options = configured;
        }
      }
    }

    Ok(())
  }

  pub fn resume(&self, command: CommandId, thread: ThreadId) -> Result {
    self.decide(|state| Ok(((), Self::resumed(state, command, thread)?)))
  }

  fn resumed(
    state: &State,
    command: CommandId,
    thread: ThreadId,
  ) -> Result<Commit> {
    let current = state
      .threads()
      .get(&thread)
      .context(error::ThreadNotFound { id: thread })?;

    ensure!(current.paused, error::QueueNotPaused { id: thread });

    Ok(Commit {
      enqueue: current
        .harness
        .iter()
        .flat_map(|harness| {
          state.queue(thread).into_iter().map(|(run, _)| {
            Self::enqueue(
              command,
              &Effect::StartTurn {
                harness: harness.clone(),
                run,
                thread,
              },
            )
          })
        })
        .collect(),
      events: vec![Event::QueueResumed { thread }],
      ..Commit::default()
    })
  }

  pub async fn rewind(
    &self,
    command: CommandId,
    run: RunId,
    files: bool,
  ) -> Result {
    let (sender, receiver) = oneshot::channel();

    self.0.rewinding.lock().unwrap().insert(command, sender);

    self
      .decide(|state| {
        let target = state
          .runs()
          .get(&run)
          .context(error::RunNotFound { id: run })?;

        ensure!(!target.rewound, error::RunRewound { id: run });

        let thread = target.thread;

        ensure! {
          !files || !state.worktree_busy(thread),
          error::WorktreeShared { id: thread },
        }

        let checkpoint = if files {
          Some(
            target
              .checkpoint
              .clone()
              .context(error::RunNoCheckpoint { id: run })?,
          )
        } else {
          None
        };

        let effect = Effect::Rewind { checkpoint, thread };

        Ok((
          (),
          Commit::new()
            .enqueue(command, thread, &effect)
            .event(Event::ThreadRewound { run, thread }),
        ))
      })
      .inspect_err(|_| {
        self.0.rewinding.lock().unwrap().remove(&command);
      })?;

    match receiver.await {
      Ok(Err(message)) => error::Rewind { message }.fail(),
      Ok(Ok(())) | Err(_) => Ok(()),
    }
  }

  pub fn run_automation(
    &self,
    command: CommandId,
    id: AutomationId,
  ) -> Result<(ThreadId, RunId)> {
    self.decide(|state| self.fire(state, command, id, None, Timestamp::now()))
  }

  async fn run_session(
    self,
    grant: Option<Grant>,
    id: SessionId,
    events: mpsc::UnboundedReceiver<ProviderEvent>,
    session: Arc<dyn Session>,
  ) {
    tokio::spawn(self.clone().supervise(grant, id, events, session))
      .await
      .ok();

    self.0.sessions.remove(id);

    if let Err(error) = self.session_over(id) {
      eprintln!(
        "error: failed to end session `{id}`: {}",
        ErrorChain(&error)
      );
    }
  }

  fn running(&self, session: SessionId) -> Option<RunId> {
    self.0.state.borrow().session_run(session).map(|(id, _)| id)
  }

  fn running_sessions(&self, thread: ThreadId) -> Vec<SessionId> {
    self
      .0
      .state
      .borrow()
      .live_sessions(thread)
      .map(|(id, _)| id)
      .collect()
  }

  async fn schedule(self) {
    loop {
      let now = Timestamp::now();

      self.tick(now);

      let next = {
        let state = self.0.state.borrow();

        state
          .automations()
          .values()
          .filter(|automation| !automation.paused)
          .filter_map(|automation| automation.next)
          .chain(state.threads().values().filter_map(|thread| thread.snoozed))
          .min()
      };

      let delay = match next {
        Some(next) if next <= now => self.0.timing.poll,
        Some(next) => next.saturating_duration_since(now).min(Self::TICK),
        None => Self::TICK,
      };

      tokio::time::timeout(delay, self.0.schedule.notified())
        .await
        .ok();
    }
  }

  pub async fn send(
    &self,
    command: CommandId,
    thread: ThreadId,
    harness: HarnessName,
    text: String,
    attachments: Vec<Attachment>,
    interrupt: bool,
  ) -> Result<RunId> {
    ensure! {
      !text.trim().is_empty() || !attachments.is_empty(),
      error::PromptEmpty,
    }

    for attachment in &attachments {
      ensure! {
        attachment.path().is_file(),
        error::AttachmentNotFound { attachment: attachment.clone() },
      }
    }

    self
      .deliver(
        command,
        thread,
        harness,
        Prompt {
          attachments,
          origin: Origin::User,
          steer: interrupt,
          text,
        },
      )
      .await
  }

  pub fn serve_tools(&self, tools: Arc<dyn ToolServer>) {
    self.0.tools.set(tools).ok();
  }

  fn session(&self, id: SessionId) -> Result<Arc<dyn Session>> {
    self
      .0
      .sessions
      .get(id)
      .context(error::SessionNotLive { id })
  }

  fn session_over(&self, id: SessionId) -> Result {
    self.decide(|state| {
      let approvals = state
        .pending_approvals()
        .filter(|(_, approval)| approval.session == id)
        .map(|(approval, _)| Event::ApprovalExpired {
          id: approval,
          reason: "session ended".into(),
        });

      let run = state
        .session_run(id)
        .map(|(run, _)| Self::finished(run, TurnOutcome::session_ended()));

      Ok((
        (),
        Commit::new()
          .events(approvals.chain(run).chain([Event::SessionEnded { id }])),
      ))
    })
  }

  fn settle(&self, events: Vec<Event>, settle: Settle) -> Result {
    let commit = Commit::new().settle(settle);

    self
      .decide(|_| Ok(((), commit.clone().events(events))))
      .or_else(|error| {
        eprintln!(
          "error: failed to record an effect's outcome: {}",
          ErrorChain(&error)
        );

        self.decide(|_| Ok(((), commit)))
      })
  }

  async fn setup(
    &self,
    thread: ThreadId,
    worktree: &Utf8Path,
    root: &Utf8Path,
  ) -> Result {
    let file = ProjectFile::load(worktree).await?;

    for path in file.clone {
      if let Err(error) = path.clone_into(worktree, root).await {
        eprintln!("error: {}", ErrorChain(&error));
      }
    }

    for command in file.setup {
      self.append(Event::WorktreeSetup {
        command: command.0.clone(),
        thread,
      })?;

      command.run(worktree, root).await?;
    }

    Ok(())
  }

  fn shared(state: &State, thread: ThreadId, worktree: &Utf8Path) -> bool {
    state.threads().iter().any(|(other, open)| {
      *other != thread
        && open.state == ThreadState::Open
        && open.worktree == worktree
    })
  }

  fn sign_in(&self, name: &HarnessName, method: &str) -> Result {
    let harness = self.harness(name)?;

    let previous = self
      .0
      .state
      .borrow()
      .harnesses()
      .get(name)
      .filter(|probe| {
        probe.auth.iter().any(|candidate| {
          candidate.id == method && candidate.kind == AuthKind::Agent
        })
      })
      .cloned()
      .context(error::SignInMethodNotFound {
        harness: name.clone(),
        method,
      })?;

    self.record(&Event::HarnessProbed {
      harness: name.clone(),
      probe: Probe {
        message: None,
        status: ProbeStatus::Checking,
        ..previous.clone()
      },
    });

    let orchestrator = self.clone();

    let method = method.to_owned();

    tokio::spawn(async move {
      let probe =
        match orchestrator.0.driver.sign_in(harness.clone(), method).await {
          Ok(()) => orchestrator.inspect(&harness).await,
          Err(error) => Probe {
            message: Some(ErrorChain(&error).to_string()),
            ..previous
          },
        };

      orchestrator.record(&Event::HarnessProbed {
        harness: harness.name,
        probe,
      });
    });

    Ok(())
  }

  fn skipped(
    id: AutomationId,
    automation: &Automation,
    due: Timestamp,
    now: Timestamp,
    reason: String,
  ) -> Event {
    Event::AutomationSkipped {
      id,
      next: automation.spec.schedule.advance(due, now, &Local),
      reason,
    }
  }

  pub fn snooze_thread(
    &self,
    id: ThreadId,
    until: Option<Timestamp>,
  ) -> Result {
    let Some(until) = until else {
      return self.append(Event::ThreadWoke { id });
    };

    self.append(Event::ThreadSnoozed { id, until })?;

    self.0.schedule.notify_one();

    Ok(())
  }

  pub(crate) fn start(
    &self,
    session: SessionId,
    run: RunId,
    text: &str,
    attachments: Vec<Attachment>,
  ) -> Result<Start> {
    let Some(live) = self.0.sessions.get(session) else {
      return Ok(Start::Over);
    };

    let start = self.decide(|state| {
      let refuse = |start| Ok((start, Commit::new()));

      let Some(thread) = state
        .sessions()
        .get(&session)
        .filter(|session| session.state == SessionState::Running)
        .and_then(|session| state.threads().get(&session.thread))
      else {
        return refuse(Start::Over);
      };

      if state.session_run(session).is_some() {
        return refuse(Start::Busy);
      }

      if self.0.worktrees.leased(&thread.worktree) {
        return refuse(Start::Leased(thread.worktree.clone()));
      }

      if state
        .runs()
        .get(&run)
        .is_some_and(|run| run.state != RunState::Queued)
      {
        return refuse(Start::Withdrawn);
      }

      Ok((
        Start::Started,
        Commit::new().event(Event::RunStarted {
          id: run,
          prompt: text.into(),
          session,
        }),
      ))
    })?;

    if start != Start::Started {
      return Ok(start);
    }

    if live
      .start_turn(TurnInput {
        attachments,
        run,
        text: text.into(),
      })
      .is_err()
    {
      self.append(Event::RunFailed {
        id: run,
        message: "session supervisor exited".into(),
        transcript: Transcript::default(),
      })?;
    }

    Ok(start)
  }

  #[cfg(any(test, feature = "fixture"))]
  pub async fn start_session(
    &self,
    thread: ThreadId,
    harness: &HarnessName,
  ) -> Result<SessionId> {
    self
      .state()
      .wait_for(|state| {
        state
          .threads()
          .get(&thread)
          .is_none_or(|thread| !thread.worktree_state.pending())
      })
      .await
      .ok();

    self
      .start_session_until(thread, harness, std::future::pending())
      .await
  }

  async fn start_session_until(
    &self,
    thread: ThreadId,
    harness: &HarnessName,
    abandon: impl Future<Output = ()>,
  ) -> Result<SessionId> {
    self
      .0
      .state
      .subscribe()
      .wait_for(|state| {
        let Some(current) = state.threads().get(&thread) else {
          return true;
        };

        state
          .threads()
          .iter()
          .filter(|(other, open)| {
            **other != thread && open.worktree == current.worktree
          })
          .all(|(_, open)| !open.worktree_state.pending())
          && state.live_sessions(thread).next().is_none()
      })
      .await
      .ok();

    let Thread {
      harness: locked,
      project,
      worktree,
      ..
    } = self.ensure_worktree(thread).await?;

    Self::lock(&self.0.state.borrow(), thread, harness)?;

    let harness = self.harness(harness)?;

    let (resume, history) = {
      let state = self.0.state.borrow();

      let resume = state
        .sessions()
        .values()
        .rfind(|session| {
          session.thread == thread && session.harness == harness.name
        })
        .and_then(|session| session.native.clone())
        .map(|native| Resume {
          cost: state.spent(&native),
          native,
        });

      (resume, Self::history(&state, thread))
    };

    let id = SessionId::generate();

    let grant = self
      .0
      .tools
      .get()
      .map(|tools| Grant::issue(tools, project, thread, id, &harness));

    let open = self.0.driver.open(OpenSession {
      cwd: worktree,
      harness: harness.clone(),
      history,
      log: self.0.data.join(Self::LOGS).join(format!("{id}.log")),
      mcp: grant.as_ref().map(Grant::mcp),
      resume,
    });

    let opened = tokio::select! {
      opened = open => opened,
      () = abandon => return error::SessionAbandoned { thread }.fail(),
    };

    if let Err(mikage_provider::Error::Unauthenticated { .. }) = &opened {
      self.unauthenticated(&harness.name)?;
    }

    let Opened {
      events,
      native,
      options,
      session,
    } = opened?;

    let session = Arc::<dyn Session>::from(session);

    self.0.sessions.start(
      id,
      session.clone(),
      self.clone().run_session(grant, id, events, session.clone()),
      || {
        self.append(Event::SessionStarted {
          capabilities: session.capabilities().clone(),
          harness: harness.name.clone(),
          id,
          native: Some(native),
          thread,
        })
      },
    )?;

    let stale = self
      .0
      .state
      .borrow()
      .harnesses()
      .get(&harness.name)
      .is_some_and(|probe| probe.status != ProbeStatus::Ready);

    if stale {
      self.probe_harness(harness.clone());
    }

    if !options.is_empty() {
      self.append(Event::SessionConfigured {
        id,
        options: options.clone(),
      })?;
    }

    if locked.is_none() {
      self.defaults(thread, &harness.name)?;
    }

    if let Err(error) = self.restore_choices(id, thread, options).await {
      self.end(id).await;
      return Err(error);
    }

    Ok(id)
  }

  async fn start_turn(
    &self,
    thread: ThreadId,
    harness: &HarnessName,
  ) -> Vec<Event> {
    let run = loop {
      self.idle(thread).await;

      let first = {
        let state = self.0.state.borrow();

        if state
          .threads()
          .get(&thread)
          .is_some_and(|thread| thread.paused)
        {
          return Vec::new();
        }

        let Some(first) = state.queue(thread).first().map(|(id, _)| *id) else {
          return Vec::new();
        };

        first
      };

      let session = match self.live(thread) {
        Some(session) => Ok(session),
        None => match self
          .start_session_until(thread, harness, self.withdrawn(first))
          .await
        {
          Err(Error::SessionAbandoned { .. }) => return Vec::new(),
          session => session,
        },
      };

      let Some((run, prompt, attachments)) = self
        .0
        .state
        .borrow()
        .queue(thread)
        .first()
        .map(|(id, run)| (*id, run.prompt.clone(), run.attachments.clone()))
      else {
        return Vec::new();
      };

      let started = match session {
        Ok(session) => {
          if let Err(error) = self.checkpoint(thread, run).await {
            eprintln!(
              "error: failed to checkpoint run `{run}`: {}",
              ErrorChain(&error)
            );
          }

          self.start(session, run, &prompt, attachments)
        }
        Err(error) => Err(error),
      };

      match started {
        Ok(Start::Busy | Start::Over | Start::Withdrawn) => {}
        Ok(Start::Leased(path)) => self.0.worktrees.released(&path).await,
        Ok(Start::Started) => break run,
        Err(error) => {
          return vec![Event::RunFailed {
            id: run,
            message: ErrorChain(&error).to_string(),
            transcript: Transcript::default(),
          }];
        }
      }
    };

    self
      .0
      .state
      .subscribe()
      .wait_for(|state| {
        state
          .runs()
          .get(&run)
          .is_none_or(|run| run.state != RunState::Running)
      })
      .await
      .ok();

    Vec::new()
  }

  pub fn state(&self) -> watch::Receiver<State> {
    self.0.state.subscribe()
  }

  async fn steer(&self, active: RunId, run: RunId) {
    let (session, turn) = {
      let state = self.0.state.borrow();

      let Some(queued) = state.runs().get(&run) else {
        return;
      };

      (
        state.runs().get(&active).and_then(|active| active.session),
        TurnInput {
          attachments: queued.attachments.clone(),
          run,
          text: queued.prompt.clone(),
        },
      )
    };

    let live = session
      .and_then(|session| self.session(session).ok())
      .filter(|live| live.capabilities().contains(Capability::Steer));

    let (Some(session), Some(live)) = (session, live) else {
      self.cancel(active).await.ok();
      return;
    };

    self.decline(session).await;

    live.steer(active, turn).ok();
  }

  pub async fn stop(&self, id: RunId) -> Result {
    self.decide(|state| {
      let run = state.runs().get(&id).context(error::RunNotFound { id })?;

      ensure! {
        run.state == RunState::Running,
        error::RunNotRunning { id },
      }

      let thread = run.thread;

      let pause =
        !state.queue(thread).is_empty() && !state.threads()[&thread].paused;

      Ok((
        (),
        Commit::new().events(pause.then_some(Event::QueuePaused { thread })),
      ))
    })?;

    self.cancel(id).await
  }

  fn stream(&self, session: SessionId, run: RunId, event: AgentEvent) {
    if self.running(session) == Some(run)
      && self.0.streams.push(run, session, event)
    {
      self.flush(run);
    }
  }

  pub fn subscribe(&self, after: u64) -> Result<Subscription> {
    self.0.streams.subscribe(&self.0.store, after)
  }

  fn summarizable(state: &State, id: RunId) -> Vec<Range<usize>> {
    let Some(run) = state.runs().get(&id) else {
      return Vec::new();
    };

    let project = state
      .threads()
      .get(&run.thread)
      .map(|thread| thread.project);

    if !state.settings().summaries(project) {
      return Vec::new();
    }

    run
      .closed()
      .into_iter()
      .filter(|group| {
        !run.summaries.contains_key(&group.start)
          && run.transcript.items()[group.clone()]
            .iter()
            .filter(|item| matches!(item, Item::ToolCall { .. }))
            .count()
            >= Self::SUMMARY_CALLS
      })
      .collect()
  }

  async fn summarize(&self, id: RunId) -> Result<Vec<Event>> {
    self
      .0
      .summarizing
      .lock()
      .unwrap()
      .entry(id)
      .or_default()
      .dequeue();

    let (firsts, harness, generation) = {
      let state = self.0.state.borrow();

      let groups = Self::summarizable(&state, id);

      if groups.is_empty() {
        return Ok(Vec::new());
      }

      let run = &state.runs()[&id];

      let Some(thread) = state.threads().get(&run.thread) else {
        return Ok(Vec::new());
      };

      let Some(harness) = self.0.harnesses.generator(state.settings(), thread)
      else {
        return Ok(Vec::new());
      };

      let steps = groups
        .iter()
        .map(|group| {
          StepGroup::new(
            run.transcript.items(),
            group.clone(),
            &thread.worktree,
          )
        })
        .collect::<Vec<StepGroup>>();

      let prompt = SummaryPrompt::fit(&steps, &run.prompt);

      let count = prompt.groups.len();

      let model = state
        .settings()
        .text_model(Some(thread.project), &harness.name);

      (
        groups[..count]
          .iter()
          .map(|group| group.start)
          .collect::<Vec<usize>>(),
        harness,
        Generation {
          model,
          prompt: prompt.render(),
          timeout: Self::SUMMARY_TIMEOUT,
        },
      )
    };

    if !self
      .0
      .summarizing
      .lock()
      .unwrap()
      .entry(id)
      .or_default()
      .request()
    {
      return Ok(Vec::new());
    }

    let reply = self.0.driver.generate(&harness, generation).await?;

    let summaries =
      Reply(&reply)
        .summaries(firsts.len())
        .context(error::SummaryReply {
          harness: harness.name.clone(),
          run: id,
        })?;

    Ok(
      firsts
        .into_iter()
        .zip(summaries)
        .map(|(first, summary)| Event::StepsSummarized {
          first,
          run: id,
          summary,
        })
        .collect(),
    )
  }

  async fn supervise(
    self,
    grant: Option<Grant>,
    id: SessionId,
    mut events: mpsc::UnboundedReceiver<ProviderEvent>,
    session: Arc<dyn Session>,
  ) {
    let mut flush = tokio::time::interval(self.0.timing.flush);

    loop {
      let event = tokio::select! {
        event = events.recv() => event,
        _ = flush.tick() => {
          for run in self.0.streams.of(id) {
            self.flush(run);
          }

          continue;
        }
      };

      let Some(event) = event else {
        break;
      };

      match event {
        ProviderEvent::Commands { commands } => {
          let changed = self
            .0
            .state
            .borrow()
            .sessions()
            .get(&id)
            .is_none_or(|session| session.commands != commands);

          if changed {
            self.record(&Event::SessionCommands { commands, id });
          }
        }
        ProviderEvent::Configured { options } => {
          self.record(&Event::SessionConfigured { id, options });
        }
        ProviderEvent::ItemDelta { event, run } => self.stream(id, run, event),
        ProviderEvent::Jobs { jobs } => {
          self.record(&Event::SessionJobs { id, jobs });
        }
        ProviderEvent::Quota { quota } => {
          let changed = {
            let state = self.0.state.borrow();

            state.sessions().get(&id).is_none_or(|session| {
              state
                .quotas()
                .get(&session.harness)
                .is_none_or(|entry| entry.quota != quota)
            })
          };

          if changed {
            self.record(&Event::QuotaUpdated {
              at: Timestamp::now(),
              quota,
              session: id,
            });
          }
        }
        ProviderEvent::RequestOpened {
          detail,
          input,
          options,
          request,
          run,
          title,
        } => {
          let requested = self.decide(|state| {
            ensure! {
              state
                .session_run(id)
                .is_some_and(|(running, _)| running == run),
              error::RunNotRunning { id: run },
            }

            Ok((
              (),
              Commit::new().event(Event::ApprovalRequested {
                detail,
                id: request,
                input,
                options,
                session: id,
                title,
              }),
            ))
          });

          if requested.is_err() {
            session
              .respond(request, ApprovalResponse::Declined)
              .await
              .ok();
          }
        }
        ProviderEvent::TurnEnded { outcome, run } => {
          self.end_turn(id, run).await;

          self.record(&Self::finished(run, outcome));
        }
        ProviderEvent::TurnStarted { notice, run } => {
          let notice =
            notice.unwrap_or_else(|| "Continued on its own".to_owned());

          self.wake(id, run, notice);
        }
        ProviderEvent::TurnSteered { next, outcome, run } => {
          self.end_turn(id, run).await;

          let finished = Self::finished(run, outcome);

          let thread = self
            .0
            .state
            .borrow()
            .runs()
            .get(&next)
            .filter(|run| run.state == RunState::Queued)
            .map(|run| run.thread);

          let Some(thread) = thread else {
            self.record(&finished);
            continue;
          };

          if let Err(error) = self.checkpoint(thread, next).await {
            eprintln!(
              "error: failed to checkpoint run `{next}`: {}",
              ErrorChain(&error)
            );
          }

          let started = self.decide(|state| {
            let started = state
              .runs()
              .get(&next)
              .filter(|run| run.state == RunState::Queued)
              .map(|run| Event::RunStarted {
                id: next,
                prompt: run.prompt.clone(),
                session: id,
              });

            Ok(((), Commit::new().event(finished.clone()).events(started)))
          });

          if started.is_err() {
            self.record(&finished);
          }
        }
        ProviderEvent::Used { run, usage } => {
          self.record(&Event::UsageRecorded {
            at: Timestamp::now(),
            run,
            usage,
          });
        }
      }
    }

    drop(grant);
  }

  async fn sweep(self) {
    let mut interval = tokio::time::interval(self.0.timing.cleanup);

    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
      interval.tick().await;

      if let Err(error) = self.cleanup(CommandId::generate(), false).await {
        eprintln!(
          "error: failed to clean up worktrees: {}",
          ErrorChain(&error)
        );
      }
    }
  }

  fn thread(&self, id: ThreadId) -> Result<Thread> {
    self
      .0
      .state
      .borrow()
      .threads()
      .get(&id)
      .cloned()
      .context(error::ThreadNotFound { id })
  }

  fn thread_created(
    &self,
    command: CommandId,
    project: ProjectId,
    title: &str,
    base: Option<String>,
  ) -> (ThreadId, Commit) {
    let id = ThreadId::generate();

    (
      id,
      Commit {
        enqueue: vec![Self::enqueue(
          command,
          &Effect::AddWorktree {
            base,
            checkpoint: None,
            thread: id,
          },
        )],
        events: vec![Event::ThreadCreated {
          id,
          parent: None,
          pending: true,
          project,
          title: title.into(),
          worktree: self.0.worktrees.path(id),
        }],
        ..Commit::default()
      },
    )
  }

  fn tick(&self, now: Timestamp) {
    let woke = self
      .0
      .state
      .borrow()
      .threads()
      .iter()
      .filter(|(_, thread)| thread.snoozed.is_some_and(|until| until <= now))
      .map(|(id, _)| *id)
      .collect::<Vec<ThreadId>>();

    for id in woke {
      if let Err(error) = self.append(Event::ThreadWoke { id }) {
        eprintln!(
          "error: failed to wake thread `{id}`: {}",
          ErrorChain(&error)
        );
      }
    }

    let due = self
      .0
      .state
      .borrow()
      .automations()
      .iter()
      .filter(|(_, automation)| !automation.paused)
      .filter_map(|(id, automation)| {
        automation
          .next
          .filter(|next| *next <= now)
          .map(|next| (*id, next))
      })
      .collect::<Vec<(AutomationId, Timestamp)>>();

    for (id, due) in due {
      let result = self
        .decide(|state| {
          let Some(automation) = Self::due(state, id, due) else {
            return Ok(((), Commit::new()));
          };

          let reason = if automation.spec.schedule.missed(now, &Local) {
            Self::MISSED
          } else if Self::waiting(state, id, automation) {
            Self::WAITING
          } else {
            let (_, commit) =
              self.fire(state, CommandId::generate(), id, Some(due), now)?;

            return Ok(((), commit));
          };

          Ok((
            (),
            Commit::new().event(Self::skipped(
              id,
              automation,
              due,
              now,
              reason.into(),
            )),
          ))
        })
        .or_else(|error| {
          self.decide(|state| {
            Ok((
              (),
              Commit::new().events(Self::due(state, id, due).map(
                |automation| {
                  Self::skipped(
                    id,
                    automation,
                    due,
                    now,
                    ErrorChain(&error).to_string(),
                  )
                },
              )),
            ))
          })
        });

      if let Err(error) = result {
        eprintln!(
          "error: failed to run automation `{id}`: {}",
          ErrorChain(&error)
        );
      }
    }
  }

  async fn title(
    &self,
    id: ThreadId,
    harness: &HarnessName,
    run: RunId,
  ) -> Result<Vec<Event>> {
    let (harness, generation) = {
      let state = self.0.state.borrow();

      let thread = state
        .threads()
        .get(&id)
        .context(error::ThreadNotFound { id })?;

      let run = state
        .runs()
        .get(&run)
        .context(error::RunNotFound { id: run })?;

      let project = Some(thread.project);

      let harness = state
        .settings()
        .text_harness(project)
        .unwrap_or_else(|| harness.clone());

      let attachments = run
        .attachments
        .iter()
        .map(|attachment| attachment.name().to_owned())
        .collect::<Vec<String>>();

      let generation = Generation {
        model: state.settings().text_model(project, &harness),
        prompt: TitlePrompt {
          attachments: &attachments,
          message: &run.prompt,
          project: state
            .projects()
            .get(&thread.project)
            .map(|project| project.name.as_str()),
          title_len: Reply::TITLE_LEN,
        }
        .render(),
        timeout: Self::TITLE_TIMEOUT,
      };

      (harness, generation)
    };

    let reply = self
      .0
      .driver
      .generate(&self.harness(&harness)?, generation)
      .await?;

    let title = Reply(&reply)
      .title()
      .context(error::TitleInvalid { reply })?;

    Ok(vec![Event::ThreadTitled { id, title }])
  }

  fn turn(&self, thread: ThreadId, id: RunId) -> Result<(String, String)> {
    let state = self.0.state.borrow();

    let run = state.runs().get(&id).context(error::RunNotFound { id })?;

    ensure! {
      run.thread == thread,
      error::RunThread { run: id, thread },
    }

    run
      .checkpoint
      .clone()
      .zip(run.end.clone())
      .context(error::RunNoTurnDiff { id })
  }

  fn unauthenticated(&self, harness: &HarnessName) -> Result {
    let probe = self.0.state.borrow().harnesses().get(harness).cloned();

    self.append(Event::HarnessProbed {
      harness: harness.clone(),
      probe: Probe {
        account: None,
        auth: probe.map_or_default(|probe| probe.auth),
        message: None,
        options: Vec::new(),
        status: ProbeStatus::Unauthenticated,
        support: None,
        version: None,
      },
    })
  }

  fn untitled(state: &State, id: ThreadId, prompt: &str) -> bool {
    state.threads().get(&id).is_some_and(|thread| {
      thread.title == PromptText::title(prompt)
        && state.settings().titles(Some(thread.project))
    }) && state.runs_of(id).next().is_none()
  }

  fn upcoming(schedule: &Schedule) -> Result<Option<Timestamp>> {
    let next = schedule.next(Timestamp::now(), &Local);

    ensure! {
      next.is_some(),
      error::ScheduleExpired,
    }

    Ok(next)
  }

  pub fn update_automation(
    &self,
    id: AutomationId,
    spec: AutomationSpec,
  ) -> Result {
    self.decide(|state| {
      let automation = Self::automation(state, id)?;

      self.admit(state, &spec, state.home(automation))?;

      let next = if automation.paused {
        None
      } else if automation.spec.schedule == spec.schedule {
        automation.next
      } else {
        Self::upcoming(&spec.schedule)?
      };

      Ok((
        (),
        Commit::new().event(Event::AutomationUpdated { id, next, spec }),
      ))
    })?;

    self.0.schedule.notify_one();

    Ok(())
  }

  #[cfg(test)]
  fn use_gh(&self, program: Utf8PathBuf) {
    *self.0.gh.lock().unwrap() = program;
  }

  pub fn view_thread(&self, run: RunId, thread: ThreadId) -> Result {
    if self.thread(thread)?.viewed == Some(run) {
      return Ok(());
    }

    self.append(Event::ThreadViewed { run, thread })
  }

  pub async fn wait_task(&self, id: TaskId, timeout: Duration) -> Result<bool> {
    self.0.waiting.lock().unwrap().push(id);

    tokio::time::timeout(
      timeout,
      self.state().wait_for(|state| {
        state
          .tasks()
          .get(&id)
          .is_none_or(|task| task.outcome.is_some())
      }),
    )
    .await
    .ok();

    let finished = {
      let mut waiting = self.0.waiting.lock().unwrap();

      if let Some(index) = waiting.iter().position(|waiting| *waiting == id) {
        waiting.swap_remove(index);
      }

      self
        .0
        .state
        .borrow()
        .tasks()
        .get(&id)
        .context(error::TaskNotFound { id })?
        .outcome
        .is_some()
    };

    if finished {
      self.acknowledge(id)?;
    }

    Ok(finished)
  }

  fn waiting(state: &State, id: AutomationId, automation: &Automation) -> bool {
    state.home(automation).is_some_and(|thread| {
      state.runs_of(thread).any(|(_, run)| {
        run.state == RunState::Queued
          && run.origin == Origin::Automation { automation: id }
      })
    })
  }

  fn wake(&self, session: SessionId, run: RunId, prompt: String) {
    let woken = self.decide(|state| {
      let Some(thread) =
        state.sessions().get(&session).map(|session| session.thread)
      else {
        return Ok(((), Commit::new()));
      };

      let checkpoint = state
        .runs_of(thread)
        .rfind(|(_, run)| !run.state.is_active() && run.session.is_some())
        .and_then(|(_, run)| run.end.clone())
        .map(|checkpoint| Event::RunCheckpointed {
          checkpoint,
          id: run,
        });

      Ok((
        (),
        Commit::new()
          .event(Event::RunQueued {
            attachments: Vec::new(),
            id: run,
            origin: Origin::Harness,
            prompt: prompt.clone(),
            steer: false,
            thread,
          })
          .events(checkpoint)
          .event(Event::RunStarted {
            id: run,
            prompt,
            session,
          }),
      ))
    });

    if let Err(error) = woken {
      eprintln!("error: failed to start run `{run}`: {}", ErrorChain(&error));
    }
  }

  async fn withdrawn(&self, run: RunId) {
    self
      .0
      .state
      .subscribe()
      .wait_for(|state| {
        state
          .runs()
          .get(&run)
          .is_none_or(|run| run.state != RunState::Queued)
      })
      .await
      .ok();
  }

  async fn work(self) {
    loop {
      let claim = self.0.store.lock().unwrap().claim(Timestamp::now());

      match claim {
        Ok(Some(claim)) => {
          tokio::spawn(self.clone().perform(claim));
        }
        Ok(None) => {
          tokio::time::timeout(self.0.timing.poll, self.0.notify.notified())
            .await
            .ok();
        }
        Err(error) => {
          eprintln!("error: failed to claim effect: {}", ErrorChain(&error));
          self.fail(Failure::Database);
          break;
        }
      }
    }
  }

  async fn write(&self, thread: &Thread, prompt: String) -> Result<String> {
    let (harness, generation) = {
      let state = self.0.state.borrow();

      let harness = self
        .0
        .harnesses
        .generator(state.settings(), thread)
        .context(error::GeneratorMissing)?;

      let generation = Generation {
        model: state
          .settings()
          .text_model(Some(thread.project), &harness.name),
        prompt,
        timeout: Self::WRITE_TIMEOUT,
      };

      (harness, generation)
    };

    Ok(self.0.driver.generate(&harness, generation).await?)
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    indoc::{formatdoc, indoc},
    mikage_protocol::{
      Approval, ApprovalOption, ApprovalOptionKind, ApprovalState,
      Capabilities, Cleanup, CommitState, ConfigOption, ConfigValue,
      ContextWindow, Cost, Exposure, Fork, Quota, QuotaMeter, QuotaPool, Run,
      Scope, SettingValue, SlashCommand, Support, ThreadState, Tokens,
      ToolCallStatus, ToolDetail, ToolKind, Usage,
    },
    mikage_provider::{DriverKind, Instructions, Versions},
    mikage_provider_acp::Acp,
    mikage_provider_pi::Pi,
    tempfile::TempDir,
  };

  #[tokio::test]
  async fn cancel() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let session = orchestrator
      .start_session(thread, &"foo".parse().unwrap())
      .await
      .unwrap();

    let run = fixture.prompt(session, "wait");

    fixture
      .wait(|state| !state.runs()[&run].transcript.items().is_empty())
      .await;

    orchestrator.cancel(run).await.unwrap();

    let state = fixture
      .wait(|state| state.runs()[&run].state != RunState::Running)
      .await;

    assert_eq!(
      state.runs()[&run].state,
      RunState::Completed {
        stop_reason: StopReason::Cancelled,
      },
    );

    assert_eq!(
      orchestrator.cancel(run).await.unwrap_err().to_string(),
      format!("run `{run}` is not running"),
    );

    let missing = RunId::generate();

    assert_eq!(
      orchestrator.cancel(missing).await.unwrap_err().to_string(),
      format!("run `{missing}` not found"),
    );

    orchestrator.end_session(session).await.unwrap();
  }

  #[tokio::test]
  async fn cancel_declines_approvals() {
    let fixture = Fixture::default();

    let (_, run) = delegation(&fixture, "foo", "ask").await;

    let approval = fixture
      .wait(|state| state.pending_approvals().count() > 0)
      .await
      .pending_approvals()
      .next()
      .unwrap()
      .0;

    fixture.orchestrator.cancel(run).await.unwrap();

    let state = fixture
      .wait(|state| state.runs()[&run].state != RunState::Running)
      .await;

    assert_eq!(
      state.approvals()[&approval].state,
      ApprovalState::Resolved {
        response: ApprovalResponse::Declined,
      },
    );

    assert_eq!(
      state.runs()[&run].state,
      RunState::Completed {
        stop_reason: StopReason::Cancelled,
      },
    );
  }

  #[tokio::test]
  async fn send_declines_approvals() {
    let fixture = Fixture::default();

    let (thread, run) = delegation(&fixture, "foo", "ask").await;

    fixture
      .wait(|state| state.pending_approvals().count() > 0)
      .await;

    let next = fixture
      .orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "foo".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    let state = fixture
      .wait(|state| !state.runs()[&next].state.is_active())
      .await;

    assert_eq!(
      state
        .approvals()
        .values()
        .map(|approval| approval.state.clone())
        .collect::<Vec<ApprovalState>>(),
      [ApprovalState::Resolved {
        response: ApprovalResponse::Declined,
      }],
    );

    assert_eq!(
      state.runs()[&run].state,
      RunState::Completed {
        stop_reason: StopReason::Cancelled,
      },
    );
  }

  #[tokio::test]
  async fn errors() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let repository = &fixture.repository;

    let session = SessionId::generate();

    assert_eq!(
      orchestrator
        .start(session, RunId::generate(), "foo", Vec::new())
        .unwrap(),
      Start::Over,
    );

    assert_eq!(
      orchestrator
        .send(
          CommandId::generate(),
          ThreadId::generate(),
          "foo".parse().unwrap(),
          " ".into(),
          Vec::new(),
          false,
        )
        .await
        .unwrap_err()
        .to_string(),
      "prompt is empty",
    );

    let thread = ThreadId::generate();

    assert_eq!(
      orchestrator
        .start_session(thread, &"foo".parse().unwrap())
        .await
        .unwrap_err()
        .to_string(),
      format!("thread `{thread}` not found"),
    );

    let empty = repository.with_file_name("empty");

    std::fs::create_dir(&empty).unwrap();

    assert!(
      std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(&empty)
        .status()
        .unwrap()
        .success()
    );

    assert_eq!(
      orchestrator
        .open_project(&empty)
        .await
        .unwrap_err()
        .to_string(),
      format!(
        "git repository `{empty}` has no commits: commit once before opening \
         it"
      ),
    );

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator.open_project(repository).await.unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    assert_eq!(
      orchestrator
        .start_session(thread, &"baz".parse().unwrap())
        .await
        .unwrap_err()
        .to_string(),
      "harness `baz` not found",
    );
  }

  #[tokio::test]
  async fn close_while_ending() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (thread, run) = delegation(&fixture, "foo", "baz").await;

    let session = fixture
      .wait(|state| !state.runs()[&run].state.is_active())
      .await
      .runs()[&run]
      .session
      .unwrap();

    let (ended, closed) = tokio::join!(
      orchestrator.end_session(session),
      orchestrator.close_thread(CommandId::generate(), thread),
    );

    ended.unwrap();

    closed.unwrap();
  }

  #[tokio::test]
  async fn close_after_turn() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let run = orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "wait".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    fixture
      .wait(|state| state.runs()[&run].state == RunState::Running)
      .await;

    orchestrator
      .close_thread_after_turn(CommandId::generate(), thread)
      .unwrap();

    assert_eq!(
      orchestrator.state().borrow().threads()[&thread].state,
      ThreadState::Open,
    );

    orchestrator.cancel(run).await.unwrap();

    fixture
      .wait(|state| state.threads()[&thread].state == ThreadState::Closed)
      .await;
  }

  #[tokio::test]
  async fn configure_harnesses() {
    #[track_caller]
    fn change(key: &str, value: Option<&str>) -> Change {
      let key = key.parse::<SettingKey>().unwrap();

      Change {
        value: value.map(|value| key.value(value)),
        key,
        scope: Scope::Global,
      }
    }

    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let baz = "baz".parse::<HarnessName>().unwrap();

    orchestrator
      .configure_settings(vec![
        change("harness.baz.base", Some("foo")),
        change("harness.baz.label", Some("Baz")),
        change("harness.baz.secret.QUX", Some("quux")),
      ])
      .unwrap();

    fixture
      .wait(|state| {
        state
          .harnesses()
          .get(&baz)
          .is_some_and(|probe| probe.status == ProbeStatus::Ready)
      })
      .await;

    assert_eq!(
      orchestrator
        .harnesses()
        .into_iter()
        .find(|harness| harness.name == baz)
        .unwrap(),
      Harness {
        env: [("QUX".into(), "quux".into())].into(),
        label: "Baz".into(),
        name: baz.clone(),
        ..Fixture::harness("foo", &[])
      },
    );

    assert_eq!(
      std::fs::read_to_string(fixture.data.join("secrets.json")).unwrap(),
      "{\n  \"baz\": {\n    \"QUX\": \"quux\"\n  }\n}",
    );

    assert!(
      !std::fs::read(fixture.data.join(Orchestrator::DATABASE))
        .unwrap()
        .windows(4)
        .any(|window| window == b"quux"),
    );

    orchestrator
      .configure_settings(vec![change("harness.foo.label", Some("Foo"))])
      .unwrap();

    assert_eq!(
      orchestrator.state().borrow().harnesses()[&baz].status,
      ProbeStatus::Ready,
    );

    orchestrator
      .configure_settings(vec![
        change("harness.baz.args", Some(r#"["bar"]"#)),
        change("harness.baz.program", Some("bob")),
      ])
      .unwrap();

    assert_eq!(
      orchestrator
        .harnesses()
        .into_iter()
        .find(|harness| harness.name == baz)
        .map(|harness| (harness.args, harness.program)),
      Some((vec!["bar".to_owned()], "bob".to_owned())),
    );

    orchestrator
      .configure_settings(vec![change("harness.baz.enabled", Some("false"))])
      .unwrap();

    fixture
      .wait(|state| state.harnesses()[&baz].status == ProbeStatus::Disabled)
      .await;

    orchestrator
      .configure_settings(
        [
          "harness.baz.args",
          "harness.baz.base",
          "harness.baz.enabled",
          "harness.baz.label",
          "harness.baz.program",
          "harness.baz.secret.QUX",
        ]
        .map(|key| change(key, None))
        .to_vec(),
      )
      .unwrap();

    fixture
      .wait(|state| !state.harnesses().contains_key(&baz))
      .await;

    assert_eq!(
      std::fs::read_to_string(fixture.data.join("secrets.json")).unwrap(),
      "{}",
    );

    for (changes, expected) in [
      (
        vec![change("harness.foo.base", Some("bar"))],
        "harness `foo` is built in",
      ),
      (
        vec![change("harness.baz.base", Some("qux"))],
        "harness `qux` is not built in",
      ),
      (
        vec![Change {
          key: "harness.baz.secret.QUX".parse().unwrap(),
          scope: Scope::Global,
          value: Some(SettingValue::Bool(true)),
        }],
        "setting `harness.baz.secret.QUX` takes the secret as text",
      ),
    ] {
      assert_eq!(
        orchestrator
          .configure_settings(changes)
          .unwrap_err()
          .to_string(),
        expected,
      );
    }

    let project = ProjectId::generate();

    assert_eq!(
      orchestrator
        .configure_settings(vec![Change {
          scope: Scope::Project(project),
          ..change("harness.baz.secret.QUX", Some("quux"))
        }])
        .unwrap_err()
        .to_string(),
      format!("project `{project}` not found"),
    );

    assert_eq!(
      std::fs::read_to_string(fixture.data.join("secrets.json")).unwrap(),
      "{}",
    );
  }

  #[tokio::test]
  async fn machine() {
    let fixture = Fixture::default();

    let Response::Machine { machine } = fixture
      .orchestrator
      .execute(None, Command::Machine)
      .await
      .unwrap()
    else {
      panic!("unexpected response");
    };

    assert!(machine.cores > 0);
    assert!((0.0..=100.0).contains(&machine.cpu));
    assert!((1..=machine.disk.total).contains(&machine.disk.used));
    assert!((1..=machine.memory.total).contains(&machine.memory.used));
    assert_ne!(machine.host, "");
  }

  #[tokio::test]
  async fn harnesses() {
    let fixture = Fixture::default();

    assert_eq!(
      fixture
        .orchestrator
        .execute(None, Command::Harnesses)
        .await
        .unwrap(),
      Response::Harnesses {
        harnesses: ["foo", "bar", "auth"]
          .map(|name| {
            let harness = Fixture::harness(name, &[]);

            HarnessInfo {
              args: harness.args,
              base: None,
              builtin: true,
              enabled: true,
              env: harness.env,
              label: name.into(),
              name: name.parse().unwrap(),
              program: "sh".into(),
              secrets: BTreeSet::new(),
            }
          })
          .map(|info| HarnessInfo {
            env: if info.name == "auth".parse().unwrap() {
              Fixture::harness(
                "auth",
                &[(
                  "FAKE_AGENT_ERROR",
                  r#"{"code":-32000,"message":"Authentication required"}"#,
                )],
              )
              .env
            } else {
              info.env
            },
            ..info
          })
          .to_vec(),
      },
    );
  }

  #[tokio::test]
  async fn subscribe() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    assert_eq!(
      orchestrator
        .open_project(&fixture.repository)
        .await
        .unwrap(),
      project,
    );

    let thread = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    let Subscription {
      mut notices,
      records,
      ..
    } = orchestrator.subscribe(0).unwrap();

    assert_eq!(
      records
        .iter()
        .map(|record| record.sequence)
        .collect::<Vec<u64>>(),
      [1, 2],
    );

    assert_eq!(orchestrator.subscribe(2).unwrap().records, []);

    orchestrator
      .close_thread(CommandId::generate(), thread)
      .await
      .unwrap();

    let Notice::Event(record) = notices.recv().await.unwrap() else {
      panic!("expected event");
    };

    assert!(record.at.is_some());

    assert_eq!(
      Record { at: None, ..record },
      Record {
        at: None,
        event: Event::ThreadClosed { id: thread },
        sequence: 3,
      },
    );
  }

  #[tokio::test]
  async fn recover() {
    let dir = TempDir::new().unwrap();

    let data = Utf8Path::from_path(dir.path()).unwrap();

    let approval = ApprovalId::generate();

    let project = ProjectId::generate();

    let run = RunId::generate();

    let session = SessionId::generate();

    let thread = ThreadId::generate();

    let mut store = Store::open(&data.join("mikage.redb")).unwrap();

    for event in [
      Event::ProjectCreated {
        id: project,
        name: "foo".into(),
        root: "/foo".into(),
      },
      Event::ThreadCreated {
        id: thread,
        parent: None,
        pending: false,
        project,
        title: "bar".into(),
        worktree: "/baz".into(),
      },
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: "foo".parse().unwrap(),
        id: session,
        native: None,
        thread,
      },
      Event::RunStarted {
        id: run,
        prompt: "foo".into(),
        session,
      },
      Event::ApprovalRequested {
        detail: ToolDetail::default(),
        id: approval,
        input: false,
        options: Vec::new(),
        session,
        title: "foo".into(),
      },
    ] {
      store
        .commit(
          Timestamp::from(1),
          Commit::new().event(event),
          &State::default(),
        )
        .unwrap();
    }

    drop(store);

    let state = Orchestrator::open(
      data,
      mikage_provider_acp::Acp,
      Vec::new(),
      Timing::default(),
    )
    .unwrap()
    .state()
    .borrow()
    .clone();

    assert_eq!(
      state.runs()[&run].state,
      RunState::Failed {
        message: "server restarted".into(),
      },
    );

    assert_eq!(
      state.approvals()[&approval].state,
      ApprovalState::Expired {
        reason: "server restarted".into(),
      },
    );

    assert_eq!(state.sessions()[&session].state, SessionState::Ended);
  }

  #[tokio::test]
  async fn effect_panic() {
    struct Foo;

    impl Driver for Foo {
      fn open(
        &self,
        _: OpenSession,
      ) -> mikage_provider::BoxFuture<'_, mikage_provider::Result<Opened>>
      {
        panic!("foo");
      }

      fn probe(&self, _: &Harness) -> mikage_provider::BoxFuture<'_, Probe> {
        Box::pin(async { Probe::new(ProbeStatus::Ready) })
      }

      fn sign_in(
        &self,
        _: Harness,
        _: String,
      ) -> mikage_provider::BoxFuture<'_, mikage_provider::Result> {
        unreachable!();
      }

      fn text(
        &self,
        _: &Harness,
        _: Generation,
      ) -> mikage_provider::BoxFuture<
        '_,
        mikage_provider::Result<String, mikage_provider::BoxError>,
      > {
        unreachable!();
      }
    }

    let fixture = Fixture::open(
      Foo,
      vec![Harness {
        text: None,
        ..Fixture::harness("foo", &[])
      }],
      Timing::default(),
    );

    let (_, run) = delegation(&fixture, "foo", "bar").await;

    assert_eq!(
      fixture.orchestrator.state().borrow().runs()[&run].state,
      RunState::Failed {
        message: "effect panicked".into(),
      },
    );
  }

  #[tokio::test]
  async fn effects_resume_after_restart() {
    let fixture = Fixture::default();

    let dir = TempDir::new().unwrap();

    let data = Utf8Path::from_path(dir.path()).unwrap();

    let project = ProjectId::generate();

    let thread = ThreadId::generate();

    let worktree = data.join("worktrees").join(thread.to_string());

    let run = RunId::generate();

    let restored = ThreadId::generate();

    let next = RunId::generate();

    Store::open(&data.join("mikage.redb"))
      .unwrap()
      .commit(
        Timestamp::from(1),
        Commit {
          enqueue: [
            Effect::StartTurn {
              harness: "foo".parse().unwrap(),
              run,
              thread,
            },
            Effect::AddWorktree {
              base: None,
              checkpoint: None,
              thread,
            },
            Effect::StartTurn {
              harness: "foo".parse().unwrap(),
              run: next,
              thread: restored,
            },
          ]
          .iter()
          .map(|effect| Orchestrator::enqueue(CommandId::generate(), effect))
          .collect(),
          events: vec![
            Event::ProjectCreated {
              id: project,
              name: "foo".into(),
              root: fixture.repository.clone(),
            },
            Event::ThreadCreated {
              id: thread,
              parent: None,
              pending: true,
              project,
              title: "bar".into(),
              worktree: worktree.clone(),
            },
            Event::RunQueued {
              attachments: Vec::new(),
              id: run,
              origin: Origin::User,
              prompt: "foo".into(),
              steer: false,
              thread,
            },
            Event::QueuePaused { thread },
            Event::ThreadCreated {
              id: restored,
              parent: None,
              pending: true,
              project,
              title: "baz".into(),
              worktree: data.join("worktrees").join(restored.to_string()),
            },
            Event::WorktreeSetup {
              command: "foo".into(),
              thread: restored,
            },
            Event::RunQueued {
              attachments: Vec::new(),
              id: next,
              origin: Origin::User,
              prompt: "foo".into(),
              steer: false,
              thread: restored,
            },
          ],
          ..Commit::default()
        },
        &State::default(),
      )
      .unwrap();

    committed(&fixture.repository);

    git(
      &fixture.repository,
      &["worktree", "add", "--no-checkout", worktree.as_str()],
    );

    git(
      &fixture.repository,
      &[
        "worktree",
        "lock",
        "--reason=initializing",
        worktree.as_str(),
      ],
    );

    let state = tokio::time::timeout(
      Duration::from_secs(5),
      Orchestrator::open(
        data,
        mikage_provider_acp::Acp,
        Vec::new(),
        Timing::default(),
      )
      .unwrap()
      .state()
      .wait_for(|state| {
        [thread, restored].iter().all(|thread| {
          state.threads()[thread].worktree_state == WorktreeState::Ready
        })
      }),
    )
    .await
    .unwrap()
    .unwrap()
    .clone();

    assert!(worktree.join("bar").is_file());

    assert_eq!(state.runs()[&run].state, RunState::Queued);
  }

  #[tokio::test]
  async fn abandon() {
    let dir = TempDir::new().unwrap();

    let root = Utf8Path::from_path(dir.path()).unwrap();

    let fifo = root.join("foo");

    let ready = root.join("bar");

    assert!(
      std::process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap()
        .success()
    );

    let fixture = Fixture::open(
      Acp,
      vec![Harness {
        args: vec![
          "-c".into(),
          format!(
            "[ -e {ready} ] || {{ echo > {fifo}; exec sleep 60; }}\n{}",
            Fixture::AGENT,
          ),
        ],
        ..Fixture::harness("foo", &[])
      }],
      Timing::default(),
    );

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let send = |text: &str| {
      orchestrator.send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        text.into(),
        Vec::new(),
        false,
      )
    };

    let first = send("baz").await.unwrap();

    tokio::task::spawn_blocking(move || std::fs::read(fifo))
      .await
      .unwrap()
      .unwrap();

    std::fs::write(&ready, "").unwrap();

    orchestrator.cancel(first).await.unwrap();

    let second = send("baz").await.unwrap();

    let state = fixture
      .wait(|state| {
        !matches!(
          state.runs()[&second].state,
          RunState::Queued | RunState::Running
        )
      })
      .await;

    assert_eq!(state.runs()[&first].state, RunState::Cancelled);

    assert_eq!(
      state.runs()[&second].state,
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
    );
  }

  #[tokio::test]
  async fn base() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let repository = &fixture.repository;

    let git = |args: &[&str]| {
      let output = std::process::Command::new("git")
        .arg("-C")
        .arg(repository)
        .args(["-c", "user.name=foo", "-c", "user.email=foo@bar"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
      assert!(output.status.success());
      String::from_utf8(output.stdout)
        .unwrap()
        .trim_end()
        .to_owned()
    };

    for (branch, setup) in [
      (
        "foo",
        indoc! {r#"
          clone = ["garply", "waldo"]
          setup = ["echo $MIKAGE_ROOT > bar", "cat garply/fred > plugh || true"]
        "#},
      ),
      ("baz", r#"setup = ["exit 3"]"#),
      ("corge", "grault = 1"),
    ] {
      git(&["checkout", "-q", "-b", branch]);
      std::fs::write(repository.join("mikage.toml"), setup).unwrap();
      git(&["add", "."]);
      git(&["commit", "-q", "-m", branch]);
      git(&["checkout", "-q", "-"]);
    }

    std::fs::create_dir(repository.join("garply")).unwrap();
    std::fs::write(repository.join("garply/fred"), "thud").unwrap();

    let project = orchestrator.open_project(repository).await.unwrap();

    let create = |base| {
      orchestrator.create_thread(CommandId::generate(), project, "qux", base)
    };

    assert_eq!(
      create(Some("quux")).await.unwrap_err().to_string(),
      "no branch or commit named `quux`",
    );

    let fixture = &fixture;

    let settled = |thread| async move {
      fixture
        .wait(|state| !state.threads()[&thread].worktree_state.pending())
        .await
        .threads()[&thread]
        .clone()
    };

    let thread = settled(create(Some("foo")).await.unwrap()).await;

    assert_eq!(thread.worktree_state, WorktreeState::Ready);

    assert_eq!(thread.base, Some(git(&["rev-parse", "foo"])));

    assert_eq!(
      std::fs::read_to_string(thread.worktree.join("bar")).unwrap(),
      format!("{repository}\n"),
    );

    assert_eq!(
      std::fs::read_to_string(thread.worktree.join("plugh")).unwrap(),
      if cfg!(target_os = "macos") {
        "thud"
      } else {
        ""
      },
    );

    let thread = settled(create(Some("baz")).await.unwrap()).await;

    assert_eq!(
      thread.worktree_state,
      WorktreeState::Failed {
        message: "setup command `exit 3` failed with exit status: 3\n".into(),
      },
    );

    let thread = settled(create(Some("corge")).await.unwrap()).await;

    assert_eq!(
      thread.worktree_state,
      WorktreeState::Failed {
        message: formatdoc! {"
          failed to parse `{}/mikage.toml`: TOML parse error at line 1, column 1
            |
          1 | grault = 1
            | ^^^^^^
          unknown field `grault`, expected `clone` or `setup`
        ", thread.worktree},
      },
    );

    let thread = settled(create(None).await.unwrap()).await;

    assert_eq!(thread.worktree_state, WorktreeState::Ready);

    assert!(!thread.worktree.join("mikage.toml").exists());
  }

  #[tokio::test]
  async fn scratch() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator.open_scratch().await.unwrap();

    assert_eq!(orchestrator.open_scratch().await.unwrap(), project);

    assert_eq!(
      orchestrator.state().borrow().projects()[&project],
      Project {
        name: "No project".into(),
        root: fixture.data.join("scratch"),
        scratch: true,
      },
    );

    let thread = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    let state = fixture
      .wait(|state| !state.threads()[&thread].worktree_state.pending())
      .await;

    assert_eq!(
      state.threads()[&thread].worktree_state,
      WorktreeState::Ready
    );
  }

  #[tokio::test]
  async fn receipts() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let id = CommandId::generate();

    let thread = orchestrator
      .create_thread(id, project, "foo", None)
      .await
      .unwrap();

    assert_eq!(
      orchestrator
        .execute(
          Some(id),
          Command::CreateThread {
            base: None,
            project,
            title: "foo".into(),
          },
        )
        .await
        .unwrap(),
      Response::ThreadCreated { thread },
    );

    let id = CommandId::generate();

    let response = orchestrator
      .delegate(
        id,
        Delegation {
          harness: "foo".parse().unwrap(),
          parent: thread,
          prompt: "foo".into(),
          title: "bar".into(),
          workspace: Workspace::Shared,
        },
      )
      .unwrap();

    assert_eq!(
      orchestrator
        .execute(
          Some(id),
          Command::Delegate {
            harness: "foo".parse().unwrap(),
            parent: thread,
            prompt: "foo".into(),
            title: "bar".into(),
            workspace: Workspace::Shared,
          },
        )
        .await
        .unwrap(),
      response,
    );

    let id = CommandId::generate();

    let send = || {
      orchestrator.execute(
        Some(id),
        Command::Send {
          attachments: Vec::new(),
          harness: Some("foo".parse().unwrap()),
          interrupt: false,
          text: "foo".parse().unwrap(),
          thread,
        },
      )
    };

    let response = send().await.unwrap();

    assert_eq!(send().await.unwrap(), response);

    let id = CommandId::generate();

    let create = || {
      orchestrator.execute(
        Some(id),
        Command::CreateThread {
          base: Some("HEAD".into()),
          project,
          title: "foo".into(),
        },
      )
    };

    let (first, second) = tokio::join!(create(), create());

    assert_eq!(first.unwrap(), second.unwrap());

    let state = orchestrator.state().borrow().clone();

    assert_eq!(state.threads().len(), 3);

    assert_eq!(state.runs().len(), 2);
  }

  #[tokio::test]
  async fn session() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let repository = &fixture.repository;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator.open_project(repository).await.unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let worktree = orchestrator.state().borrow().threads()[&thread]
      .worktree
      .clone();

    assert_eq!(
      worktree,
      orchestrator
        .0
        .data
        .join("worktrees")
        .join(thread.to_string()),
    );

    let session = orchestrator
      .start_session(thread, &"foo".parse().unwrap())
      .await
      .unwrap();

    assert!(worktree.join(".git").exists());

    let mut notices = orchestrator.subscribe(0).unwrap().notices;

    let run = fixture.prompt(session, "ask");

    let approval = fixture
      .wait(|state| state.pending_approvals().count() > 0)
      .await
      .pending_approvals()
      .next()
      .unwrap()
      .0;

    let transcript =
      Transcript::from(vec![Item::Message { text: "ask".into() }]);

    assert_eq!(
      orchestrator.subscribe(0).unwrap().tails,
      [Tail {
        run,
        session,
        transcript: transcript.clone(),
      }],
    );

    orchestrator
      .resolve(
        approval,
        ApprovalResponse::Selected {
          option: "allow".into(),
        },
      )
      .await
      .unwrap();

    let update = loop {
      if let Notice::Update(update) = notices.recv().await.unwrap() {
        break update;
      }
    };

    assert_eq!(
      update,
      Update {
        event: AgentEvent::MessageChunk { text: "ask".into() },
        run,
        session,
      },
    );

    fixture
      .wait(|state| state.runs()[&run].state != RunState::Running)
      .await;

    assert_eq!(
      orchestrator.state().borrow().runs()[&run].transcript,
      transcript,
    );

    assert_eq!(orchestrator.subscribe(0).unwrap().tails, []);

    orchestrator.end_session(session).await.unwrap();

    assert_eq!(
      std::fs::read_to_string(
        orchestrator
          .0
          .data
          .join("logs")
          .join(format!("{session}.log"))
      )
      .unwrap(),
      "initialize\nsession/new\nsession/prompt\nresponse\n",
    );

    orchestrator
      .close_thread(CommandId::generate(), thread)
      .await
      .unwrap();

    fixture.wait(|_| !worktree.exists()).await;

    let state = orchestrator.state().borrow().clone();

    assert_eq!(
      state.approvals()[&approval],
      Approval {
        detail: ToolDetail {
          input: Some(r#"{"command":"bar"}"#.into()),
          kind: ToolKind::Execute,
          ..ToolDetail::default()
        },
        index: 1,
        input: false,
        options: vec![
          ApprovalOption {
            id: "allow".into(),
            kind: ApprovalOptionKind::AllowOnce,
            name: "Allow".into(),
          },
          ApprovalOption {
            id: "reject".into(),
            kind: ApprovalOptionKind::RejectOnce,
            name: "Reject".into(),
          },
        ],
        run: Some(run),
        session,
        state: ApprovalState::Resolved {
          response: ApprovalResponse::Selected {
            option: "allow".into(),
          },
        },
        title: "bar".into(),
      },
    );

    assert_eq!(
      state.runs()[&run],
      Run {
        attachments: Vec::new(),
        changes: Vec::new(),
        checkpoint: None,
        end: None,
        origin: Origin::User,
        prompt: "ask".into(),
        rewound: false,
        session: Some(session),
        state: RunState::Completed {
          stop_reason: StopReason::EndTurn,
        },
        steer: false,
        summaries: BTreeMap::new(),
        thread,
        transcript: vec![Item::Message { text: "ask".into() }].into(),
      },
    );

    assert_eq!(state.sessions()[&session].state, SessionState::Ended);

    assert_eq!(
      state.sessions()[&session].capabilities,
      [Capability::Configure, Capability::McpHttp]
        .into_iter()
        .collect(),
    );

    assert_eq!(state.threads()[&thread].state, ThreadState::Closed);
  }

  #[tokio::test]
  async fn send_while_ending() {
    let fixture = Fixture::open(
      Acp,
      vec![Harness {
        args: vec![
          "-c".into(),
          format!("trap '' TERM\n{}\nsleep 60", Fixture::AGENT),
        ],
        ..Fixture::harness("foo", &[])
      }],
      Timing::default(),
    );

    let orchestrator = &fixture.orchestrator;

    let (thread, run) = delegation(&fixture, "foo", "baz").await;

    let session = fixture
      .wait(|state| !state.runs()[&run].state.is_active())
      .await
      .runs()[&run]
      .session
      .unwrap();

    let (ended, sent) = tokio::join!(
      orchestrator.end_session(session),
      orchestrator.send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "foo".into(),
        Vec::new(),
        false,
      ),
    );

    ended.unwrap();

    let sent = sent.unwrap();

    let state = fixture
      .wait(|state| !state.runs()[&sent].state.is_active())
      .await;

    assert_eq!(
      state.runs()[&sent].state,
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
    );
  }

  #[tokio::test]
  async fn session_over() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (_, run) = delegation(&fixture, "foo", "ask").await;

    let state = fixture
      .wait(|state| state.pending_approvals().next().is_some())
      .await;

    let session = state.runs()[&run].session.unwrap();

    orchestrator.session_over(session).unwrap();

    let state = orchestrator.state().borrow().clone();

    assert_eq!(state.pending_approvals().count(), 0);

    assert_eq!(
      state.runs()[&run].state,
      RunState::Failed {
        message: "session ended".into(),
      },
    );

    assert_eq!(state.sessions()[&session].state, SessionState::Ended);
  }

  #[tokio::test]
  async fn settle_keeps_uncommitted_worktree() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let worktree = fixture
      .wait(|state| {
        state.threads()[&thread].worktree_state == WorktreeState::Ready
      })
      .await
      .threads()[&thread]
      .worktree
      .clone();

    std::fs::write(worktree.join("foo"), "bar").unwrap();

    orchestrator
      .append(Event::ThreadClosed { id: thread })
      .unwrap();

    let effect = Effect::RemoveWorktree { thread };

    orchestrator.effect(&effect).await.unwrap();

    assert_eq!(
      std::fs::read_to_string(worktree.join("foo")).unwrap(),
      "bar"
    );

    std::fs::remove_file(worktree.join("foo")).unwrap();

    orchestrator.effect(&effect).await.unwrap();

    assert!(!worktree.exists());
  }

  #[tokio::test]
  async fn reopen() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    fixture
      .wait(|state| {
        state.threads()[&thread].worktree_state == WorktreeState::Ready
      })
      .await;

    orchestrator
      .close_thread(CommandId::generate(), thread)
      .await
      .unwrap();

    let run = orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "bar".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    let state = fixture
      .wait(|state| {
        matches!(state.runs()[&run].state, RunState::Completed { .. })
      })
      .await;

    let reopened = &state.threads()[&thread];

    assert_eq!(
      (reopened.state, &reopened.worktree_state),
      (ThreadState::Open, &WorktreeState::Ready),
    );

    assert_eq!(
      Repository::branch(&reopened.worktree).await.unwrap(),
      Some(format!("mikage/{thread}")),
    );
  }

  #[tokio::test]
  async fn reopen_thread() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let Thread { base, worktree, .. } = fixture
      .wait(|state| {
        state.threads()[&thread].worktree_state == WorktreeState::Ready
      })
      .await
      .threads()[&thread]
      .clone();

    assert_eq!(
      orchestrator
        .reopen_thread(CommandId::generate(), thread)
        .unwrap_err()
        .to_string(),
      format!("thread `{thread}` is open"),
    );

    std::fs::write(worktree.join("foo"), "bar").unwrap();

    for args in [
      &["switch", "-q", "-c", "bar"][..],
      &["add", "foo"],
      &["commit", "-q", "-m", "foo"],
      &["remote", "add", "origin", "/foo"],
    ] {
      assert!(
        std::process::Command::new("git")
          .args(["-c", "user.name=foo", "-c", "user.email=foo@bar"])
          .args(["-c", "commit.gpgsign=false"])
          .args(args)
          .current_dir(&worktree)
          .status()
          .unwrap()
          .success()
      );
    }

    orchestrator
      .diff(thread, &DiffOptions::default())
      .await
      .unwrap();

    orchestrator
      .close_thread(CommandId::generate(), thread)
      .await
      .unwrap();

    fixture.wait(|_| !worktree.exists()).await;

    orchestrator
      .reopen_thread(CommandId::generate(), thread)
      .unwrap();

    let state = fixture
      .wait(|state| {
        state.threads()[&thread].worktree_state == WorktreeState::Ready
      })
      .await;

    assert_eq!(state.threads()[&thread].state, ThreadState::Open);

    assert_eq!(state.threads()[&thread].base, base);

    assert_eq!(state.threads()[&thread].branch.as_deref(), Some("bar"));

    assert_eq!(state.threads()[&thread].remote.as_deref(), Some("origin"));

    assert_eq!(
      std::fs::read_to_string(worktree.join("foo")).unwrap(),
      "bar"
    );
  }

  #[tokio::test]
  async fn reopen_shared() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (parent, _) = delegation(&fixture, "foo", "foo").await;

    let (_, child, _) = delegate(orchestrator, parent, "foo").unwrap();

    for thread in [parent, child] {
      orchestrator
        .close_thread(CommandId::generate(), thread)
        .await
        .unwrap();
    }

    let worktree = orchestrator.thread(child).unwrap().worktree;

    fixture.wait(|_| !worktree.exists()).await;

    orchestrator
      .reopen_thread(CommandId::generate(), child)
      .unwrap();

    let state = fixture
      .wait(|state| !state.threads()[&child].worktree_state.pending())
      .await;

    assert_eq!(state.threads()[&child].worktree_state, WorktreeState::Ready);

    assert_eq!(
      state.threads()[&child].branch,
      Some(Worktrees::branch(parent)),
    );
  }

  #[tokio::test]
  async fn settle_cancels_queue() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let send = |text: &str| {
      orchestrator.send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        text.into(),
        Vec::new(),
        false,
      )
    };

    let first = send("wait").await.unwrap();

    let second = send("bar").await.unwrap();

    fixture
      .wait(|state| !state.runs()[&first].transcript.items().is_empty())
      .await;

    orchestrator
      .close_thread(CommandId::generate(), thread)
      .await
      .unwrap();

    let state = orchestrator.state().borrow().clone();

    assert_eq!(
      [first, second].map(|run| state.runs()[&run].state.clone()),
      [
        RunState::Completed {
          stop_reason: StopReason::Cancelled,
        },
        RunState::Cancelled,
      ],
    );

    assert_eq!(state.threads()[&thread].state, ThreadState::Closed);
  }

  #[tokio::test]
  async fn settle_kills_harness() {
    let fixture = Fixture::new(Timing {
      stop: Duration::ZERO,
      ..Timing::default()
    });

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let run = orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "hang".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    let state = fixture
      .wait(|state| !state.runs()[&run].transcript.items().is_empty())
      .await;

    let Item::Message { text } = &state.runs()[&run].transcript.items()[0]
    else {
      panic!();
    };

    let pids = text.strip_prefix("hang ").unwrap().split(' ');

    let running = || {
      pids
        .clone()
        .filter(|pid| {
          let output = std::process::Command::new("ps")
            .args(["-o", "stat=", "-p", pid])
            .output()
            .unwrap();

          let stat = String::from_utf8(output.stdout).unwrap();

          !stat.trim().is_empty() && !stat.trim().starts_with('Z')
        })
        .count()
    };

    assert_eq!(running(), 2);

    orchestrator
      .close_thread(CommandId::generate(), thread)
      .await
      .unwrap();

    assert_eq!(running(), 0);

    assert_eq!(
      orchestrator.state().borrow().runs()[&run].state,
      RunState::Failed {
        message: "session ended".into(),
      },
    );
  }

  #[tokio::test]
  async fn delete_thread() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let thread = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    let worktree = fixture
      .wait(|state| {
        state.threads()[&thread].worktree_state == WorktreeState::Ready
      })
      .await
      .threads()[&thread]
      .worktree
      .clone();

    let session = orchestrator
      .start_session(thread, &"foo".parse().unwrap())
      .await
      .unwrap();

    let run = fixture.prompt(session, "wait");

    fixture
      .wait(|state| state.runs()[&run].state == RunState::Running)
      .await;

    assert_eq!(
      orchestrator
        .delete_thread(CommandId::generate(), thread)
        .await
        .unwrap_err()
        .to_string(),
      format!("thread `{thread}` has a running run"),
    );

    orchestrator.cancel(run).await.unwrap();

    fixture
      .wait(|state| state.runs()[&run].state != RunState::Running)
      .await;

    orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "foo".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    orchestrator.append(Event::QueuePaused { thread }).unwrap();

    let shared = ThreadId::generate();

    orchestrator
      .append(Event::ThreadCreated {
        id: shared,
        parent: None,
        pending: false,
        project,
        title: "bar".into(),
        worktree,
      })
      .unwrap();

    let kept = orchestrator
      .start_session(shared, &"foo".parse().unwrap())
      .await
      .unwrap();

    let command = CommandId::generate();

    orchestrator.delete_thread(command, thread).await.unwrap();

    let state = orchestrator.state().borrow().clone();

    assert_eq!(state.threads().keys().collect::<Vec<_>>(), [&shared]);

    assert!(state.runs().is_empty());

    assert_eq!(
      state
        .sessions()
        .iter()
        .map(|(id, session)| (*id, session.state))
        .collect::<Vec<_>>(),
      [(kept, SessionState::Running)],
    );

    let attempts = |command| {
      orchestrator
        .0
        .store
        .lock()
        .unwrap()
        .attempts(command)
        .unwrap()
        .len()
    };

    assert_eq!(attempts(command), 1);
  }

  #[tokio::test]
  async fn delete_worktree() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let thread = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    let worktree = fixture
      .wait(|state| {
        state.threads()[&thread].worktree_state == WorktreeState::Ready
      })
      .await
      .threads()[&thread]
      .worktree
      .clone();

    std::fs::write(worktree.join("foo"), "bar").unwrap();

    let effect = Effect::DeleteWorktree {
      root: fixture.repository.clone(),
      thread,
      worktree: worktree.clone(),
    };

    orchestrator.effect(&effect).await.unwrap();

    assert!(worktree.join("foo").exists());

    std::fs::remove_file(worktree.join("foo")).unwrap();

    git(&worktree, &["switch", "--quiet", "--detach"]);

    committed(&worktree);

    orchestrator.effect(&effect).await.unwrap();

    assert!(worktree.exists());

    git(&worktree, &["switch", "--quiet", "-c", "foo"]);

    orchestrator
      .append(Event::ThreadDeleted { id: thread })
      .unwrap();

    assert_eq!(
      orchestrator
        .effect(&Effect::RemoveWorktree { thread })
        .await
        .unwrap(),
      Vec::new(),
    );

    assert!(worktree.exists());

    let shared = ThreadId::generate();

    orchestrator
      .append(Event::ThreadCreated {
        id: shared,
        parent: None,
        pending: false,
        project,
        title: "bar".into(),
        worktree: worktree.clone(),
      })
      .unwrap();

    orchestrator.effect(&effect).await.unwrap();

    assert!(worktree.exists());

    orchestrator
      .append(Event::ThreadDeleted { id: shared })
      .unwrap();

    orchestrator.effect(&effect).await.unwrap();

    assert!(!worktree.exists());
  }

  async fn cleaned(
    fixture: &Fixture,
    settings: &[(SettingKey, &str)],
  ) -> Cleanup {
    for (key, value) in settings {
      fixture
        .orchestrator
        .append(Event::SettingChanged {
          key: key.clone(),
          scope: Scope::Global,
          value: Some(key.value(value)),
        })
        .unwrap();
    }

    let id = fixture
      .orchestrator
      .clean(CommandId::generate())
      .await
      .unwrap();

    fixture
      .wait(|state| {
        state
          .cleanup()
          .is_some_and(|cleanup| cleanup.id == id && cleanup.done())
      })
      .await
      .cleanup()
      .unwrap()
      .clone()
  }

  #[tokio::test]
  async fn cleanup_orphans() {
    let fixture = Fixture::default();

    let [clean, edited] =
      [ThreadId::generate(), ThreadId::generate()].map(|thread| {
        let path = fixture.data.join("worktrees").join(thread.to_string());

        git(
          &fixture.repository,
          &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            &format!("mikage/{thread}"),
            path.as_str(),
          ],
        );

        (thread, path)
      });

    std::fs::write(edited.1.join("foo"), "bar").unwrap();

    let bytes = std::fs::metadata(clean.1.join(".git")).unwrap().len();

    let id = CleanupId::generate();

    assert_eq!(
      fixture
        .orchestrator
        .effect(&Effect::CleanWorktree {
          cleanup: id,
          path: clean.1.clone(),
          thread: clean.0,
        })
        .await
        .unwrap(),
      [Event::WorktreeCleaned {
        cleanup: id,
        entry: CleanupEntry {
          outcome: CleanupOutcome::Kept {
            reason: "no rules apply".into(),
          },
          path: clean.1.clone(),
          thread: clean.0,
        },
      }],
    );

    let cleanup =
      cleaned(&fixture, &[(SettingKey::DeleteMerged, "true")]).await;

    assert_eq!(
      cleanup.entries,
      [
        CleanupEntry {
          outcome: CleanupOutcome::Kept {
            reason: "has local changes".into(),
          },
          path: edited.1.clone(),
          thread: edited.0,
        },
        CleanupEntry {
          outcome: CleanupOutcome::Removed { bytes },
          path: clean.1.clone(),
          thread: clean.0,
        },
      ],
    );

    assert!(!clean.1.exists());

    assert!(edited.1.join("foo").exists());

    git(
      &fixture.repository,
      &["rev-parse", "--verify", &format!("mikage/{}", clean.0)],
    );
  }

  type CleanupCase<'a> = (
    &'a [(SettingKey, &'a str)],
    &'a dyn Fn(ThreadId, &Utf8Path),
    Option<&'a str>,
    bool,
    bool,
  );

  async fn cleanup_cases(
    fixture: &Fixture,
    project: ProjectId,
    cases: &[CleanupCase<'_>],
  ) {
    let orchestrator = &fixture.orchestrator;

    let busy = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    started(orchestrator, busy);

    for (index, (settings, prepare, outcome, worktree, branch)) in
      cases.iter().enumerate()
    {
      let thread = orchestrator
        .create_thread(CommandId::generate(), project, "foo", None)
        .await
        .unwrap();

      let path = fixture
        .wait(|state| {
          state.threads()[&thread].worktree_state == WorktreeState::Ready
        })
        .await
        .threads()[&thread]
        .worktree
        .clone();

      prepare(thread, &path);

      let cleanup = cleaned(fixture, settings).await;

      assert_eq!(
        (
          cleanup
            .entries
            .iter()
            .filter(|entry| entry.thread == thread)
            .map(|entry| match &entry.outcome {
              CleanupOutcome::Failed { message } => message.as_str(),
              CleanupOutcome::Kept { reason } => reason.as_str(),
              CleanupOutcome::Removed { .. } => "removed",
            })
            .next(),
          path.exists(),
          std::process::Command::new("git")
            .arg("-C")
            .arg(&fixture.repository)
            .args([
              "rev-parse",
              "--verify",
              "--quiet",
              &format!("mikage/{thread}")
            ])
            .output()
            .unwrap()
            .status
            .success(),
        ),
        (*outcome, *worktree, *branch),
        "case {index}",
      );

      if path.exists() {
        git(
          &fixture.repository,
          &["worktree", "remove", "--force", path.as_str()],
        );
      }

      let sessions = fixture
        .wait(|_| true)
        .await
        .live_sessions(thread)
        .map(|(id, _)| id)
        .collect::<Vec<SessionId>>();

      for id in sessions {
        orchestrator.append(Event::SessionEnded { id }).unwrap();
      }

      orchestrator
        .delete_thread(CommandId::generate(), thread)
        .await
        .unwrap();
    }
  }

  #[tokio::test]
  async fn cleanup_keeps() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    std::fs::write(
      fixture.repository.join(".git/info/exclude"),
      "foo\nnode_modules\n",
    )
    .unwrap();

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    cleanup_cases(
      &fixture,
      project,
      &[
        (
          &[
            (SettingKey::DeleteMerged, "true"),
            (SettingKey::DeleteUnchanged, "false"),
          ],
          &|thread, worktree| {
            std::fs::write(worktree.join("qux"), "baz").unwrap();
            closed(orchestrator, thread);
          },
          Some("has local changes"),
          true,
          true,
        ),
        (
          &[(SettingKey::Keep, "tracked")],
          &|thread, worktree| {
            std::fs::write(worktree.join("qux"), "baz").unwrap();
            closed(orchestrator, thread);
          },
          Some("removed"),
          false,
          false,
        ),
        (
          &[(SettingKey::Keep, "any")],
          &|thread, worktree| {
            std::fs::write(worktree.join("foo"), "bar").unwrap();
            closed(orchestrator, thread);
          },
          Some("has local changes"),
          true,
          true,
        ),
        (
          &[],
          &|thread, worktree| {
            std::fs::create_dir(worktree.join("node_modules")).unwrap();
            std::fs::write(worktree.join("node_modules/foo"), "bar").unwrap();
            closed(orchestrator, thread);
          },
          Some("removed"),
          false,
          false,
        ),
        (
          &[],
          &|thread, worktree| {
            git(worktree, &["switch", "--quiet", "--detach"]);
            committed(worktree);
            closed(orchestrator, thread);
          },
          Some("has commits on no branch"),
          true,
          true,
        ),
      ],
    )
    .await;
  }

  #[tokio::test]
  async fn cleanup_restores() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let thread = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    let automation = orchestrator
      .create_automation(
        CommandId::generate(),
        spec(project, every(1)),
        Some(thread),
      )
      .unwrap();

    fixture
      .wait(|state| {
        state.threads()[&thread].worktree_state == WorktreeState::Ready
      })
      .await;

    orchestrator.archive_thread(thread, true).unwrap();

    cleaned(&fixture, &[(SettingKey::DeleteUnchanged, "true")]).await;

    let worktree = orchestrator.thread(thread).unwrap().worktree;

    assert!(!worktree.exists());

    let (_, run) = orchestrator
      .run_automation(CommandId::generate(), automation)
      .unwrap();

    let state = fixture
      .wait(|state| !state.runs()[&run].state.is_active())
      .await;

    assert_eq!(
      state.threads()[&thread].worktree_state,
      WorktreeState::Ready,
    );

    assert!(state.runs()[&run].checkpoint.is_some());

    assert!(worktree.exists());

    orchestrator
      .end_session(state.runs()[&run].session.unwrap())
      .await
      .unwrap();

    cleaned(&fixture, &[]).await;

    assert!(!worktree.exists());

    let cleanup = CleanupId::generate();

    assert_eq!(
      orchestrator
        .effect(&Effect::CleanWorktree {
          cleanup,
          path: worktree.clone(),
          thread,
        })
        .await
        .unwrap(),
      [Event::WorktreeCleaned {
        cleanup,
        entry: CleanupEntry {
          outcome: CleanupOutcome::Removed { bytes: 0 },
          path: worktree.clone(),
          thread,
        },
      }],
    );

    orchestrator.archive_thread(thread, false).unwrap();

    orchestrator
      .rewind(CommandId::generate(), run, true)
      .await
      .unwrap();

    assert_eq!(
      orchestrator.thread(thread).unwrap().worktree_state,
      WorktreeState::Ready,
    );

    assert!(worktree.exists());
  }

  #[tokio::test]
  async fn cleanup_rules() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    cleanup_cases(
      &fixture,
      project,
      &[
        (
          &[(SettingKey::DeleteMerged, "true")],
          &|thread, _| closed(orchestrator, thread),
          Some("removed"),
          false,
          false,
        ),
        (
          &[(SettingKey::DeleteMerged, "true")],
          &|_, _| {},
          None,
          true,
          true,
        ),
        (
          &[(SettingKey::DeleteMerged, "true")],
          &|thread, worktree| {
            committed(worktree);

            git(
              &fixture.repository,
              &["merge", "--quiet", "--ff-only", &format!("mikage/{thread}")],
            );
          },
          Some("removed"),
          false,
          false,
        ),
        (
          &[(SettingKey::DeleteMerged, "true")],
          &|_, worktree| committed(worktree),
          None,
          true,
          true,
        ),
        (
          &[
            (SettingKey::DeleteMerged, "false"),
            (SettingKey::DeleteUnchanged, "true"),
          ],
          &|thread, _| {
            orchestrator
              .append(Event::ThreadArchived { id: thread })
              .unwrap();
          },
          Some("removed"),
          false,
          true,
        ),
        (&[], &|_, _| {}, None, true, true),
        (
          &[(SettingKey::DeleteMerged, "true")],
          &|thread, worktree| {
            git(worktree, &["switch", "--quiet", "-c", "foo"]);

            orchestrator
              .append(Event::WorktreeBranched {
                branch: Some("foo".into()),
                remote: None,
                thread,
              })
              .unwrap();

            closed(orchestrator, thread);
          },
          Some("removed"),
          false,
          true,
        ),
      ],
    )
    .await;

    git(&fixture.repository, &["rev-parse", "--verify", "foo"]);
  }

  #[tokio::test]
  async fn cleanup_skips() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    cleanup_cases(
      &fixture,
      project,
      &[
        (
          &[
            (SettingKey::DeleteMerged, "true"),
            (SettingKey::DeleteUnchanged, "false"),
            (SettingKey::Keep, "any"),
          ],
          &|thread, _| {
            orchestrator.append(Event::QueuePaused { thread }).unwrap();
            orchestrator
              .append(Event::RunQueued {
                attachments: Vec::new(),
                id: RunId::generate(),
                origin: Origin::User,
                prompt: "foo".into(),
                steer: false,
                thread,
              })
              .unwrap();
            closed(orchestrator, thread);
          },
          Some("thread is running or has pending work"),
          true,
          true,
        ),
        (
          &[],
          &|thread, _| {
            started(orchestrator, thread);

            orchestrator
              .append(Event::ThreadArchived { id: thread })
              .unwrap();
          },
          Some("thread is running or has pending work"),
          true,
          true,
        ),
        (
          &[],
          &|thread, worktree| {
            git(
              worktree,
              &["switch", "--quiet", "-c", &format!("foo/{thread}")],
            );
            git(
              &fixture.repository,
              &["branch", "--quiet", "-D", &format!("mikage/{thread}")],
            );
            closed(orchestrator, thread);
          },
          None,
          true,
          false,
        ),
        (
          &[
            (SettingKey::DeleteMerged, "false"),
            (SettingKey::DeleteUnchanged, "true"),
          ],
          &|thread, worktree| {
            committed(worktree);
            closed(orchestrator, thread);
          },
          None,
          true,
          true,
        ),
        (
          &[(SettingKey::DeleteMerged, "true")],
          &|thread, worktree| {
            orchestrator
              .append(Event::ThreadCreated {
                id: ThreadId::generate(),
                parent: None,
                pending: false,
                project,
                title: "foo".into(),
                worktree: worktree.to_owned(),
              })
              .unwrap();
            closed(orchestrator, thread);
          },
          None,
          true,
          true,
        ),
      ],
    )
    .await;
  }

  fn closed(orchestrator: &Orchestrator, thread: ThreadId) {
    orchestrator
      .append(Event::ThreadClosed { id: thread })
      .unwrap();
  }

  fn committed(worktree: &Utf8Path) {
    std::fs::write(worktree.join("bar"), worktree.as_str()).unwrap();

    git(worktree, &["add", "bar"]);

    git(
      worktree,
      &[
        "-c",
        "user.name=foo",
        "-c",
        "user.email=foo@bar",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "--quiet",
        "-m",
        "foo",
      ],
    );
  }

  fn started(orchestrator: &Orchestrator, thread: ThreadId) {
    orchestrator
      .append(Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: "foo".parse().unwrap(),
        id: SessionId::generate(),
        native: None,
        thread,
      })
      .unwrap();
  }

  #[tokio::test]
  async fn cleanup_sweeps_inactive() {
    let fixture = Fixture::new(Timing {
      cleanup: Duration::from_millis(10),
      ..Timing::default()
    });

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let recent = ThreadId::generate_at(
      ThreadId::generate().unix_ms().unwrap().unsigned_abs() - 30 * 3_600_000,
    );

    let [thread, recent] = [ThreadId::generate_at(0), recent].map(|thread| {
      let effect = Effect::AddWorktree {
        base: None,
        checkpoint: None,
        thread,
      };

      let commit = Commit::new()
        .enqueue(CommandId::generate(), thread, &effect)
        .event(Event::ThreadCreated {
          id: thread,
          parent: None,
          pending: true,
          project,
          title: "foo".into(),
          worktree: fixture.data.join("worktrees").join(thread.to_string()),
        });

      orchestrator.decide(|_| Ok(((), commit))).unwrap();

      thread
    });

    fixture
      .wait(|state| {
        [thread, recent].iter().all(|thread| {
          state.threads()[thread].worktree_state == WorktreeState::Ready
        })
      })
      .await;

    orchestrator
      .append(Event::SettingChanged {
        key: SettingKey::DeleteInactive,
        scope: Scope::Global,
        value: Some(SettingValue::Integer(2)),
      })
      .unwrap();

    let state = fixture
      .wait(|state| {
        state.threads()[&thread].worktree_state == WorktreeState::Removed
          && state.cleanup().is_some_and(Cleanup::done)
      })
      .await;

    assert_eq!(
      state.threads()[&recent].worktree_state,
      WorktreeState::Ready,
    );

    let worktree = state.threads()[&thread].worktree.clone();

    assert!(!worktree.exists());

    let run = orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "foo".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    let state = fixture
      .wait(|state| {
        matches!(state.runs()[&run].state, RunState::Completed { .. })
      })
      .await;

    assert_eq!(
      state.threads()[&thread].worktree_state,
      WorktreeState::Ready,
    );

    assert!(worktree.exists());
  }

  async fn delegation(
    fixture: &Fixture,
    harness: &str,
    prompt: &str,
  ) -> (ThreadId, RunId) {
    let orchestrator = &fixture.orchestrator;

    let parent = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let run = orchestrator
      .send(
        CommandId::generate(),
        parent,
        harness.parse().unwrap(),
        prompt.into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    fixture
      .wait(|state| state.runs()[&run].state != RunState::Queued)
      .await;

    (parent, run)
  }

  fn delegate(
    orchestrator: &Orchestrator,
    parent: ThreadId,
    prompt: &str,
  ) -> Result<(TaskId, ThreadId, RunId)> {
    let Response::Delegated { run, task, thread } = orchestrator.delegate(
      CommandId::generate(),
      Delegation {
        harness: "foo".parse().unwrap(),
        parent,
        prompt: prompt.into(),
        title: "baz".into(),
        workspace: Workspace::Shared,
      },
    )?
    else {
      unreachable!()
    };

    Ok((task, thread, run))
  }

  #[tokio::test]
  async fn rewind() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (thread, first) = delegation(&fixture, "foo", "baz").await;

    let send = |text: &str| {
      orchestrator.send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        text.into(),
        Vec::new(),
        false,
      )
    };

    let finished = |run: RunId| {
      fixture.wait(move |state| {
        !matches!(
          state.runs()[&run].state,
          RunState::Queued | RunState::Running
        )
      })
    };

    let second = send("tool").await.unwrap();

    finished(second).await;

    let state = fixture
      .wait(|state| !state.threads()[&thread].changes.is_empty())
      .await;

    let worktree = state.threads()[&thread].worktree.clone();

    let references = || {
      let output = std::process::Command::new("git")
        .arg("-C")
        .arg(&fixture.repository)
        .args(["for-each-ref", "--format=%(refname) %(objectname)"])
        .arg(format!("refs/mikage/checkpoints/{thread}"))
        .output()
        .unwrap();
      String::from_utf8(output.stdout).unwrap()
    };

    assert_eq!(
      references(),
      [first, second]
        .iter()
        .flat_map(|run| {
          let run_state = &state.runs()[run];
          [
            format!(
              "refs/mikage/checkpoints/{thread}/{run} {}\n",
              run_state.checkpoint.as_ref().unwrap(),
            ),
            format!(
              "refs/mikage/checkpoints/{thread}/{run}-end {}\n",
              run_state.end.as_ref().unwrap(),
            ),
          ]
        })
        .collect::<String>(),
    );

    assert_eq!(
      std::fs::read_to_string(worktree.join("foo")).unwrap(),
      "bar\n",
    );

    orchestrator
      .rewind(CommandId::generate(), second, true)
      .await
      .unwrap();

    assert!(!worktree.join("foo").exists());

    let state = orchestrator.state().borrow().clone();

    assert_eq!(
      state
        .runs()
        .iter()
        .map(|(id, run)| (*id, run.rewound))
        .collect::<Vec<(RunId, bool)>>(),
      [(first, false), (second, true)],
    );

    assert_eq!(state.threads()[&thread].changes, []);

    assert!(
      state
        .sessions()
        .values()
        .all(|session| session.state == SessionState::Ended)
    );

    assert_eq!(
      orchestrator
        .rewind(CommandId::generate(), second, true)
        .await
        .unwrap_err()
        .to_string(),
      format!("run `{second}` is already rewound"),
    );

    let third = send("echo").await.unwrap();

    let state = finished(third).await;

    assert_eq!(
      state.runs()[&third].transcript,
      Transcript::from(vec![Item::Message {
        text: "This conversation continues from an earlier session that could \
               not be resumed. The conversation so far:\n\nUser: baz\n\n\
               Assistant: bar\n\nContinue from here. echo"
          .into(),
      }]),
    );

    let fourth = fixture.prompt(state.runs()[&third].session.unwrap(), "baz");

    finished(fourth).await;

    assert_eq!(
      orchestrator
        .rewind(CommandId::generate(), fourth, true)
        .await
        .unwrap_err()
        .to_string(),
      format!("run `{fourth}` has no checkpoint"),
    );

    orchestrator
      .rewind(CommandId::generate(), fourth, false)
      .await
      .unwrap();

    let kept = references();

    orchestrator
      .close_thread(CommandId::generate(), thread)
      .await
      .unwrap();

    fixture.wait(|_| !worktree.exists()).await;

    assert_eq!(references(), kept);

    orchestrator
      .delete_thread(CommandId::generate(), thread)
      .await
      .unwrap();

    fixture.wait(|_| references().is_empty()).await;
  }

  #[tokio::test]
  async fn rewind_race() {
    let fixture = Fixture::new(Timing {
      backoff: Duration::from_millis(1),
      ..Timing::default()
    });

    let orchestrator = &fixture.orchestrator;

    let (thread, run) = delegation(&fixture, "foo", "tool").await;

    fixture
      .wait(|state| !state.runs()[&run].state.is_active())
      .await;

    let worktree = orchestrator.thread(thread).unwrap().worktree;

    assert!(worktree.join("foo").exists());

    let (rewound, queued) = tokio::join!(
      orchestrator.rewind(CommandId::generate(), run, true),
      orchestrator.send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "foo".into(),
        Vec::new(),
        false,
      ),
    );

    rewound.unwrap();

    let queued = queued.unwrap();

    let state = fixture
      .wait(|state| !state.runs()[&queued].state.is_active())
      .await;

    assert!(!worktree.join("foo").exists());

    std::fs::remove_dir_all(&worktree).unwrap();

    assert_eq!(
      orchestrator
        .rewind(CommandId::generate(), queued, true)
        .await
        .unwrap_err()
        .to_string(),
      format!(
        "failed to rewind the files: `git read-tree --reset -u {}` failed: \
         fatal: cannot change to '{worktree}': No such file or directory",
        state.runs()[&queued].checkpoint.as_ref().unwrap(),
      ),
    );
  }

  #[tokio::test]
  async fn rewind_shared() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (parent, run) = delegation(&fixture, "foo", "baz").await;

    let (task, _, child) = delegate(orchestrator, parent, "wait").unwrap();

    fixture
      .wait(|state| {
        state.runs()[&run].state != RunState::Running
          && state.runs()[&child].state == RunState::Running
      })
      .await;

    assert_eq!(
      orchestrator
        .rewind(CommandId::generate(), run, true)
        .await
        .unwrap_err()
        .to_string(),
      format!(
        "thread `{parent}` shares its worktree with a queued or running run"
      ),
    );

    orchestrator
      .commit_changes(
        CommandId::generate(),
        parent,
        Some("foo"),
        Publish::Commit,
      )
      .unwrap();

    fixture
      .wait(|state| {
        state.threads()[&parent].commit
          == Some(CommitState::Failed {
            message: format!(
              "thread `{parent}` shares its worktree with a queued or running run"
            ),
          })
      })
      .await;

    orchestrator.cancel_task(task).await.unwrap();

    fixture
      .wait(|state| !state.runs()[&child].state.is_active())
      .await;

    orchestrator
      .rewind(CommandId::generate(), run, true)
      .await
      .unwrap();
  }

  #[tokio::test]
  async fn fork() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (thread, first) = delegation(&fixture, "foo", "baz").await;

    let send = |thread, text: &str| {
      orchestrator.send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        text.into(),
        Vec::new(),
        false,
      )
    };

    let finished = |run: RunId| {
      fixture.wait(move |state| {
        !state.runs()[&run].state.is_active()
          && state.runs()[&run].end.is_some()
      })
    };

    let second = send(thread, "tool").await.unwrap();

    let state = finished(second).await;

    std::fs::write(
      state.threads()[&thread].worktree.join("foo"),
      "qux
",
    )
    .unwrap();

    let fork = orchestrator
      .fork_thread(CommandId::generate(), thread, Some(second))
      .await
      .unwrap();

    let state = fixture
      .wait(|state| !state.threads()[&fork].changes.is_empty())
      .await;

    let forked = &state.threads()[&fork];

    assert_eq!(forked.title, "foo fork");

    assert_eq!(
      forked.fork,
      Some(Fork {
        runs: vec![first, second],
        thread,
      }),
    );

    assert_eq!(
      forked.changes,
      [FileChange {
        additions: 1,
        deletions: 0,
        path: "foo".into(),
      }],
    );

    assert_eq!(
      std::fs::read_to_string(forked.worktree.join("foo")).unwrap(),
      "bar\n",
    );

    assert_eq!(
      Repository::head(&forked.worktree).await.unwrap(),
      Repository::head(&state.threads()[&thread].worktree)
        .await
        .unwrap(),
    );

    let third = send(fork, "echo").await.unwrap();

    let state = finished(third).await;

    assert_eq!(
      state.runs()[&third].transcript,
      Transcript::from(vec![Item::Message {
        text: "This conversation continues from an earlier session that could \
               not be resumed. The conversation so far:\n\nUser: baz\n\n\
               Assistant: bar\n\nUser: tool\n\nAssistant: \n\nContinue \
               from here. echo"
          .into(),
      }]),
    );

    let id = CommandId::generate();

    let again = orchestrator.fork_thread(id, fork, None).await.unwrap();

    assert_eq!(
      orchestrator
        .execute(
          Some(id),
          Command::ForkThread {
            run: None,
            thread: fork,
          },
        )
        .await
        .unwrap(),
      Response::ThreadCreated { thread: again },
    );

    assert_eq!(
      fixture
        .wait(|state| state.threads()[&again].worktree_state
          == WorktreeState::Ready)
        .await
        .threads()[&again]
        .fork,
      Some(Fork {
        runs: vec![first, second, third],
        thread: fork,
      }),
    );

    assert_eq!(
      orchestrator
        .fork_thread(CommandId::generate(), fork, Some(first))
        .await
        .unwrap_err()
        .to_string(),
      format!("run `{first}` not found"),
    );

    assert_eq!(
      orchestrator
        .fork_thread(CommandId::generate(), again, None)
        .await
        .unwrap_err()
        .to_string(),
      format!("thread `{again}` has no finished run to fork"),
    );
  }

  #[tokio::test]
  async fn probe() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    orchestrator.probe();

    assert_eq!(
      orchestrator
        .state()
        .borrow()
        .harnesses()
        .values()
        .map(|probe| probe.status)
        .collect::<Vec<ProbeStatus>>(),
      [ProbeStatus::Checking; 3],
    );

    let state = fixture
      .wait(|state| {
        state
          .harnesses()
          .values()
          .all(|probe| probe.status != ProbeStatus::Checking)
      })
      .await;

    assert_eq!(
      state.harnesses()[&"foo".parse::<HarnessName>().unwrap()],
      Probe {
        account: None,
        auth: Vec::new(),
        message: None,
        options: vec![ConfigOption {
          category: None,
          current: "foo".into(),
          id: "foo".into(),
          name: "bar".into(),
          values: vec![
            ConfigValue {
              name: "Foo".into(),
              value: "foo".into(),
            },
            ConfigValue {
              name: "Baz".into(),
              value: "baz".into(),
            },
          ],
        }],
        status: ProbeStatus::Ready,
        support: None,
        version: None,
      },
    );
  }

  #[tokio::test]
  async fn probe_config() {
    let fixture = Fixture::open(
      Acp,
      vec![
        Harness {
          enabled: false,
          ..Fixture::harness("bar", &[])
        },
        Harness {
          versions: Versions {
            broken: Some("<1".parse().unwrap()),
            ..Versions::default()
          },
          ..Fixture::harness(
            "foo",
            &[(
              "FAKE_AGENT_INITIALIZE",
              r#"{"protocolVersion":1,"agentInfo":{"name":"foo","version":"0.1"}}"#,
            )],
          )
        },
      ],
      Timing::default(),
    );

    let orchestrator = &fixture.orchestrator;

    orchestrator.probe();

    let foo = "foo".parse::<HarnessName>().unwrap();

    let state = fixture
      .wait(|state| state.harnesses()[&foo].status == ProbeStatus::Ready)
      .await;

    assert_eq!(
      state.harnesses()[&"bar".parse::<HarnessName>().unwrap()].status,
      ProbeStatus::Disabled,
    );

    assert_eq!(state.harnesses()[&foo].support, Some(Support::Broken));

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    assert_eq!(
      orchestrator
        .send(
          CommandId::generate(),
          thread,
          "bar".parse().unwrap(),
          "foo".into(),
          Vec::new(),
          false,
        )
        .await
        .unwrap_err()
        .to_string(),
      "harness `bar` is disabled",
    );
  }

  #[tokio::test]
  async fn refresh() {
    let dir = TempDir::new().unwrap();

    let path = dir.path().join("foo");

    let fixture = Fixture::open(
      Acp,
      vec![Fixture::harness(
        "foo",
        &[("FAKE_AGENT_AUTH", path.to_str().unwrap())],
      )],
      Timing::default(),
    );

    let orchestrator = &fixture.orchestrator;

    let foo = "foo".parse::<HarnessName>().unwrap();

    orchestrator
      .execute(
        None,
        Command::Probe {
          harness: Some(foo.clone()),
        },
      )
      .await
      .unwrap();

    fixture
      .wait(|state| {
        state.harnesses()[&foo].status == ProbeStatus::Unauthenticated
      })
      .await;

    orchestrator.recheck().await;

    std::fs::write(&path, "").unwrap();

    orchestrator.recheck().await;

    orchestrator
      .execute(
        None,
        Command::Probe {
          harness: Some(foo.clone()),
        },
      )
      .await
      .unwrap();

    fixture
      .wait(|state| state.harnesses()[&foo].status == ProbeStatus::Ready)
      .await;

    assert_eq!(
      orchestrator
        .subscribe(0)
        .unwrap()
        .records
        .into_iter()
        .filter_map(|record| match record.event {
          Event::HarnessProbed { probe, .. } => Some(probe.status),
          _ => None,
        })
        .collect::<Vec<ProbeStatus>>(),
      [
        ProbeStatus::Checking,
        ProbeStatus::Unauthenticated,
        ProbeStatus::Ready,
        ProbeStatus::Checking,
        ProbeStatus::Ready,
      ],
    );

    assert_eq!(
      orchestrator
        .execute(
          None,
          Command::Probe {
            harness: Some("bar".parse().unwrap()),
          },
        )
        .await
        .unwrap_err()
        .to_string(),
      "harness `bar` not found",
    );
  }

  #[tokio::test]
  async fn sign_in() {
    let dir = TempDir::new().unwrap();

    let fixture = Fixture::open(
      Acp,
      vec![
        Fixture::harness(
          "foo",
          &[("FAKE_AGENT_AUTH", dir.path().join("foo").to_str().unwrap())],
        ),
        Fixture::harness(
          "bar",
          &[(
            "FAKE_AGENT_AUTH",
            dir.path().join("bar/baz").to_str().unwrap(),
          )],
        ),
      ],
      Timing::default(),
    );

    let orchestrator = &fixture.orchestrator;

    let sign_in = async |harness: &str, method: &str| {
      orchestrator
        .execute(
          None,
          Command::SignIn {
            harness: harness.parse().unwrap(),
            method: method.into(),
          },
        )
        .await
    };

    orchestrator.probe();

    fixture
      .wait(|state| {
        state
          .harnesses()
          .values()
          .all(|probe| probe.status == ProbeStatus::Unauthenticated)
      })
      .await;

    assert_eq!(
      sign_in("foo", "baz").await.unwrap_err().to_string(),
      "harness `foo` has no sign-in method `baz`",
    );

    sign_in("foo", "foo").await.unwrap();

    sign_in("bar", "foo").await.unwrap();

    let state = fixture
      .wait(|state| {
        state
          .harnesses()
          .values()
          .all(|probe| probe.status != ProbeStatus::Checking)
      })
      .await;

    let probe = |name: &str| {
      let probe = &state.harnesses()[&name.parse::<HarnessName>().unwrap()];
      (probe.status, probe.account.clone(), probe.message.clone())
    };

    assert_eq!(probe("foo"), (ProbeStatus::Ready, Some("foo".into()), None),);

    assert_eq!(
      probe("bar"),
      (
        ProbeStatus::Unauthenticated,
        None,
        Some(
          "failed to sign in to `bar` with `foo`: agent returned error for \
           `authenticate`: foo"
            .into()
        ),
      ),
    );
  }

  #[tokio::test]
  async fn unauthenticated() {
    let fixture = Fixture::default();

    let (_, run) = delegation(&fixture, "auth", "foo").await;

    let state = fixture
      .wait(|state| matches!(state.runs()[&run].state, RunState::Failed { .. }))
      .await;

    assert_eq!(
      state.runs()[&run].state,
      RunState::Failed {
        message: "`auth` is not signed in".into(),
      },
    );

    assert_eq!(
      state.harnesses()[&"auth".parse::<HarnessName>().unwrap()],
      Probe {
        account: None,
        auth: Vec::new(),
        message: None,
        options: Vec::new(),
        status: ProbeStatus::Unauthenticated,
        support: None,
        version: None,
      },
    );
  }

  #[tokio::test]
  async fn open_failure() {
    let fixture = Fixture::open(
      Acp,
      vec![Fixture::harness(
        "foo",
        &[("FAKE_AGENT_ERROR", r#"{"code":-32603,"message":"bar"}"#)],
      )],
      Timing::default(),
    );

    let (_, run) = delegation(&fixture, "foo", "foo").await;

    let state = fixture
      .wait(|state| matches!(state.runs()[&run].state, RunState::Failed { .. }))
      .await;

    assert_eq!(
      state.runs()[&run].state,
      RunState::Failed {
        message: "failed to open session with `foo`: agent returned error \
                  for `session/new`: bar"
          .into(),
      },
    );
  }

  #[tokio::test]
  async fn view_thread() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (thread, run) = delegation(&fixture, "foo", "foo").await;

    let state = fixture.wait(|state| state.unread(thread).is_some()).await;

    assert_eq!(state.unread(thread), Some(run));

    orchestrator.view_thread(run, thread).unwrap();

    orchestrator.view_thread(run, thread).unwrap();

    let state = orchestrator.state().borrow().clone();

    assert_eq!(state.unread(thread), None);

    assert_eq!(state.threads()[&thread].viewed, Some(run));
  }

  #[tokio::test]
  async fn diff() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (thread, _) = delegation(&fixture, "foo", "foo").await;

    let head = Repository::head(&fixture.repository).await.unwrap();

    std::fs::write(fixture.repository.join("bar"), "bar").unwrap();

    for args in [&["add", "bar"][..], &["commit", "-q", "-m", "bar"]] {
      assert!(
        std::process::Command::new("git")
          .args(["-c", "user.name=foo", "-c", "user.email=foo@bar"])
          .args(["-c", "commit.gpgsign=false"])
          .args(args)
          .current_dir(&fixture.repository)
          .status()
          .unwrap()
          .success()
      );
    }

    let project = orchestrator.thread(thread).unwrap().project;

    let mut others = Vec::new();

    for _ in 0..2 {
      others.push(
        orchestrator
          .create_thread(CommandId::generate(), project, "bar", None)
          .await
          .unwrap(),
      );
    }

    fixture
      .wait(|state| {
        others
          .iter()
          .all(|other| state.threads()[other].base.is_some())
      })
      .await;

    orchestrator
      .close_thread(CommandId::generate(), others[1])
      .await
      .unwrap();

    orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "tool".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    let state = fixture
      .wait(|state| !state.threads()[&thread].changes.is_empty())
      .await;

    assert_eq!(
      state.threads()[&thread].changes,
      [FileChange {
        additions: 1,
        deletions: 0,
        path: "foo".into(),
      }],
    );

    assert_eq!(state.threads()[&thread].base, Some(head));

    for other in others {
      assert_eq!(state.threads()[&other].changes, []);
    }

    assert_eq!(
      orchestrator
        .diff(thread, &DiffOptions::default())
        .await
        .unwrap()[0]
        .patch,
      indoc! {"
        diff --git a/foo b/foo
        new file mode 100644
        index 0000000..5716ca5
        --- /dev/null
        +++ b/foo
        @@ -0,0 +1 @@
        +bar
      "},
    );
  }

  #[tokio::test]
  async fn diff_options() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let thread = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    let worktree = fixture
      .wait(|state| !state.threads()[&thread].worktree_state.pending())
      .await
      .threads()[&thread]
      .worktree
      .clone();

    std::fs::write(
      worktree.join("foo"),
      "foo
",
    )
    .unwrap();

    for args in [&["add", "foo"][..], &["commit", "-q", "-m", "foo"]] {
      assert!(
        std::process::Command::new("git")
          .args(["-c", "user.name=foo", "-c", "user.email=foo@bar"])
          .args(["-c", "commit.gpgsign=false"])
          .args(args)
          .current_dir(&worktree)
          .status()
          .unwrap()
          .success()
      );
    }

    std::fs::write(
      worktree.join("foo"),
      "foo 
",
    )
    .unwrap();

    std::fs::write(
      worktree.join("bar"),
      "bar
",
    )
    .unwrap();

    let paths = |options| async move {
      orchestrator
        .diff(thread, &options)
        .await
        .map(|files| {
          files
            .into_iter()
            .map(|file| file.path)
            .collect::<Vec<String>>()
        })
        .map_err(|error| error.to_string())
    };

    assert_eq!(paths(DiffOptions::default()).await.unwrap(), ["bar", "foo"]);

    assert_eq!(
      paths(DiffOptions {
        ignore_whitespace: true,
        ..DiffOptions::default()
      })
      .await
      .unwrap(),
      ["bar", "foo"],
    );

    assert_eq!(
      paths(DiffOptions {
        ignore_whitespace: true,
        scope: DiffScope::Uncommitted,
        ..DiffOptions::default()
      })
      .await
      .unwrap(),
      ["bar"],
    );

    assert_eq!(
      paths(DiffOptions {
        scope: DiffScope::Uncommitted,
        ..DiffOptions::default()
      })
      .await
      .unwrap(),
      ["bar", "foo"],
    );

    assert_eq!(
      paths(DiffOptions {
        base: Some("HEAD".into()),
        ignore_whitespace: true,
        ..DiffOptions::default()
      })
      .await
      .unwrap(),
      ["bar"],
    );

    assert_eq!(
      paths(DiffOptions {
        base: Some("baz".into()),
        ..DiffOptions::default()
      })
      .await
      .unwrap_err(),
      "no common commit between `baz` and HEAD",
    );

    assert_eq!(
      orchestrator
        .thread(thread)
        .unwrap()
        .changes
        .into_iter()
        .map(|change| change.path)
        .collect::<Vec<String>>(),
      ["bar", "foo"],
    );
  }

  #[tokio::test]
  async fn turn_diff() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (thread, first) = delegation(&fixture, "foo", "foo").await;

    let second = orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "tool".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    let state = fixture
      .wait(|state| {
        !matches!(
          state.runs()[&second].state,
          RunState::Queued | RunState::Running
        )
      })
      .await;

    let runs = state.runs();

    assert_eq!(runs[&first].changes, []);

    assert_eq!(
      runs[&second].changes,
      [FileChange {
        additions: 1,
        deletions: 0,
        path: "foo".into(),
      }],
    );

    let tree = |commit: &Option<String>| {
      let output = std::process::Command::new("git")
        .arg("-C")
        .arg(&fixture.repository)
        .args([
          "rev-parse",
          &format!("{}^{{tree}}", commit.as_ref().unwrap()),
        ])
        .output()
        .unwrap();
      String::from_utf8(output.stdout).unwrap()
    };

    assert_eq!(tree(&runs[&first].end), tree(&runs[&second].checkpoint));

    let turn = |thread, run| async move {
      orchestrator
        .diff(
          thread,
          &DiffOptions {
            scope: DiffScope::Turn { run },
            ..DiffOptions::default()
          },
        )
        .await
        .map_err(|error| error.to_string())
    };

    assert_eq!(turn(thread, first).await.unwrap(), []);

    assert_eq!(
      turn(thread, second).await.unwrap(),
      [FileDiff {
        additions: 1,
        deletions: 0,
        patch: indoc! {"
          diff --git a/foo b/foo
          new file mode 100644
          index 0000000..5716ca5
          --- /dev/null
          +++ b/foo
          @@ -0,0 +1 @@
          +bar
        "}
        .into(),
        path: "foo".into(),
        truncated: false,
      }],
    );

    let other = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    fixture
      .wait(|state| {
        state.threads()[&other].worktree_state == WorktreeState::Ready
      })
      .await;

    assert_eq!(
      turn(other, second).await.unwrap_err(),
      format!("run `{second}` is not in thread `{other}`"),
    );

    let unknown = RunId::generate();

    assert_eq!(
      turn(thread, unknown).await.unwrap_err(),
      format!("run `{unknown}` not found"),
    );

    let prompted = fixture.prompt(runs[&second].session.unwrap(), "foo");

    fixture
      .wait(|state| {
        !matches!(
          state.runs()[&prompted].state,
          RunState::Queued | RunState::Running
        )
      })
      .await;

    assert_eq!(
      turn(thread, prompted).await.unwrap_err(),
      format!("run `{prompted}` has no turn diff"),
    );
  }

  #[tokio::test]
  async fn commit() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let repository = &fixture.repository;

    let remote = repository.with_file_name("remote");

    let git = |dir: &Utf8Path, args: &[&str]| {
      let output = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .unwrap();
      assert!(output.status.success());
      String::from_utf8(output.stdout)
        .unwrap()
        .trim_end()
        .to_owned()
    };

    for (key, value) in [
      ("user.name", "foo"),
      ("user.email", "foo@bar"),
      ("commit.gpgsign", "false"),
    ] {
      git(repository, &["config", key, value]);
    }

    let project = orchestrator.open_project(repository).await.unwrap();

    let fixture = &fixture;

    let ready = |thread| async move {
      fixture
        .wait(|state| !state.threads()[&thread].worktree_state.pending())
        .await
        .threads()[&thread]
        .clone()
    };

    let committed = |thread| async move {
      fixture
        .wait(|state| {
          !matches!(
            state.threads()[&thread].commit,
            Some(CommitState::Committing { .. })
          )
        })
        .await
        .threads()[&thread]
        .clone()
    };

    let commit = |thread, message: Option<&str>, publish| {
      orchestrator.execute(
        None,
        Command::Commit {
          message: message.map(str::to_owned),
          publish,
          thread,
        },
      )
    };

    let local = orchestrator
      .create_thread(CommandId::generate(), project, "bar", None)
      .await
      .unwrap();

    let Thread {
      branch, worktree, ..
    } = ready(local).await;

    assert_eq!(branch, Some(format!("mikage/{local}")));

    assert_eq!(
      commit(local, None, Publish::Push)
        .await
        .unwrap_err()
        .to_string(),
      format!("thread `{local}` has no remote to push to"),
    );

    let changes = |thread, additions| async move {
      orchestrator
        .diff(thread, &DiffOptions::default())
        .await
        .unwrap();

      let Thread {
        changes,
        uncommitted,
        ..
      } = orchestrator.thread(thread).unwrap();

      assert_eq!(
        changes,
        [FileChange {
          additions,
          deletions: 0,
          path: "foo".into(),
        }],
      );

      uncommitted
    };

    std::fs::write(worktree.join("foo"), "bar\n").unwrap();

    assert!(changes(local, 1).await);

    std::fs::write(worktree.join("foo"), "bar\nbaz\n").unwrap();

    assert!(changes(local, 2).await);

    assert_eq!(
      commit(local, Some(" baz "), Publish::Commit).await.unwrap(),
      Response::Done
    );

    let thread = committed(local).await;

    assert_eq!(
      thread.commit,
      Some(CommitState::Committed {
        commit: git(&worktree, &["rev-parse", "HEAD"]),
        pushed: false,
      }),
    );

    assert!(!thread.uncommitted);

    assert_eq!(git(&worktree, &["log", "-1", "--format=%s"]), "baz");

    commit(local, None, Publish::Commit).await.unwrap();

    assert_eq!(
      committed(local).await.commit,
      Some(CommitState::Failed {
        message: format!("no changes to commit in `{worktree}`"),
      }),
    );

    git(&worktree, &["rm", "-q", "--cached", "foo"]);

    assert!(changes(local, 2).await);

    git(
      repository.parent().unwrap(),
      &["init", "-q", "--bare", "remote"],
    );

    for name in ["backup", "origin"] {
      git(repository, &["remote", "add", name, remote.as_str()]);
    }

    let pushed = orchestrator
      .create_thread(CommandId::generate(), project, "qux", None)
      .await
      .unwrap();

    let Thread {
      remote: origin,
      worktree,
      ..
    } = ready(pushed).await;

    assert_eq!(origin.as_deref(), Some("origin"));

    std::fs::write(worktree.join("bar"), "bar\n").unwrap();

    commit(pushed, None, Publish::Push).await.unwrap();

    let thread = committed(pushed).await;

    let head = git(&worktree, &["rev-parse", "HEAD"]);

    assert_eq!(
      thread.commit,
      Some(CommitState::Committed {
        commit: head.clone(),
        pushed: true,
      }),
    );

    assert_eq!(
      git(&remote, &["rev-parse", &format!("mikage/{pushed}")]),
      head
    );

    assert_eq!(git(&worktree, &["log", "-1", "--format=%s"]), "Foo bar");

    let nowhere = repository.with_file_name("nowhere");

    git(
      repository,
      &["remote", "set-url", "origin", nowhere.as_str()],
    );

    std::fs::write(worktree.join("bar"), "baz\n").unwrap();

    orchestrator
      .diff(pushed, &DiffOptions::default())
      .await
      .unwrap();

    assert_eq!(
      orchestrator.thread(local).unwrap().changes,
      [FileChange {
        additions: 2,
        deletions: 0,
        path: "foo".into(),
      }],
    );

    commit(pushed, None, Publish::Push).await.unwrap();

    let thread = committed(pushed).await;

    assert_eq!(
      thread.commit,
      Some(CommitState::Failed {
        message: formatdoc! {"
          `git push --quiet --set-upstream origin HEAD` failed: fatal: '{nowhere}' does not appear to be a git repository
          fatal: Could not read from remote repository.

          Please make sure you have the correct access rights
          and the repository exists."
        },
      }),
    );

    assert!(!thread.uncommitted);

    git(
      repository,
      &["remote", "set-url", "origin", remote.as_str()],
    );

    commit(pushed, None, Publish::Push).await.unwrap();

    let head = git(&worktree, &["rev-parse", "HEAD"]);

    assert_eq!(
      committed(pushed).await.commit,
      Some(CommitState::Committed {
        commit: head.clone(),
        pushed: true,
      }),
    );

    assert_eq!(
      git(&remote, &["rev-parse", &format!("mikage/{pushed}")]),
      head,
    );
  }

  #[tokio::test]
  async fn defaults() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let bar = "bar".parse::<HarnessName>().unwrap();

    let configure = |scope, key, value: &str| {
      orchestrator.execute(
        None,
        Command::ConfigureSettings {
          changes: vec![Change {
            key,
            scope,
            value: Some(value.into()),
          }],
        },
      )
    };

    let option = SettingKey::Option {
      harness: bar.clone(),
      option: "foo".into(),
    };

    configure(Scope::Global, SettingKey::Harness, "bar")
      .await
      .unwrap();

    configure(Scope::Global, option.clone(), "foo")
      .await
      .unwrap();

    configure(Scope::Project(project), option, "baz")
      .await
      .unwrap();

    for (key, value) in [
      (SettingKey::Harness, "qux"),
      (
        SettingKey::Option {
          harness: "qux".parse().unwrap(),
          option: "foo".into(),
        },
        "foo",
      ),
    ] {
      assert_eq!(
        configure(Scope::Global, key, value)
          .await
          .unwrap_err()
          .to_string(),
        "harness `qux` not found",
      );
    }

    let thread = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    let Response::RunQueued { run } = orchestrator
      .execute(
        None,
        Command::Send {
          attachments: Vec::new(),
          harness: None,
          interrupt: false,
          text: "foo".parse().unwrap(),
          thread,
        },
      )
      .await
      .unwrap()
    else {
      unreachable!()
    };

    let state = fixture
      .wait(|state| {
        matches!(state.runs()[&run].state, RunState::Completed { .. })
      })
      .await;

    assert_eq!(state.threads()[&thread].harness, Some(bar.clone()));

    assert_eq!(
      state.threads()[&thread].config,
      [("foo".into(), "baz".into())].into(),
    );

    assert_eq!(
      state.sessions()[&state.runs()[&run].session.unwrap()].options[0].current,
      "baz",
    );

    let chosen = orchestrator
      .create_thread(CommandId::generate(), project, "bar", None)
      .await
      .unwrap();

    orchestrator
      .configure(chosen, "foo".into(), "foo".into())
      .await
      .unwrap();

    let session = orchestrator
      .start_session(chosen, &orchestrator.harness_of(chosen, None).unwrap())
      .await
      .unwrap();

    let state = orchestrator.state().borrow().clone();

    assert_eq!(state.sessions()[&session].harness, bar);

    assert_eq!(state.sessions()[&session].options[0].current, "foo");

    assert_eq!(
      state.threads()[&chosen].config,
      [("foo".into(), "foo".into())].into(),
    );
  }

  #[tokio::test]
  async fn delegate_wakes_parent() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (parent, first) = delegation(&fixture, "foo", "foo").await;

    fixture
      .wait(|state| state.runs()[&first].state != RunState::Running)
      .await;

    let command = Command::Delegate {
      harness: "foo".parse().unwrap(),
      parent,
      prompt: "bar".into(),
      title: "baz".into(),
      workspace: Workspace::Shared,
    };

    let id = CommandId::generate();

    let response = orchestrator
      .execute(Some(id), command.clone())
      .await
      .unwrap();

    assert_eq!(
      orchestrator.execute(Some(id), command).await.unwrap(),
      response,
    );

    let Response::Delegated { task, thread, .. } = response else {
      unreachable!()
    };

    let state = fixture
      .wait(|state| {
        state.tasks()[&task].wake.is_some_and(|wake| {
          matches!(state.runs()[&wake].state, RunState::Completed { .. })
        })
      })
      .await;

    assert_eq!(state.tasks().len(), 1);

    assert_eq!(state.threads()[&thread].parent, Some(parent));

    assert_eq!(
      state.threads()[&thread].worktree,
      state.threads()[&parent].worktree,
    );

    let task_ = &state.tasks()[&task];

    assert_eq!(task_.parent_run, None);

    assert_eq!(
      task_.outcome,
      Some(TaskOutcome::Completed {
        result: "bar".into(),
      }),
    );

    let wake = &state.runs()[&task_.wake.unwrap()];

    assert_eq!(wake.origin, Origin::Task { task });

    assert_eq!(wake.thread, parent);

    assert_eq!(
      wake.prompt,
      format!(
        "<task_result task=\"{task}\" thread=\"{thread}\" title=\"baz\" \
         status=\"completed\">\nbar\n</task_result>"
      ),
    );

    let session = orchestrator.live(thread).unwrap();

    orchestrator.end_session(session).await.unwrap();

    orchestrator
      .close_thread(CommandId::generate(), thread)
      .await
      .unwrap();

    assert_eq!(
      orchestrator
        .0
        .store
        .lock()
        .unwrap()
        .claim(Timestamp::from(i64::MAX))
        .unwrap(),
      None,
    );

    assert!(state.threads()[&parent].worktree.exists());
  }

  #[tokio::test]
  async fn delegate_follows_steer() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (parent, _) = delegation(&fixture, "foo", "foo").await;

    let running = async || {
      let (task, child, run) = delegate(orchestrator, parent, "wait").unwrap();

      fixture
        .wait(|state| state.runs()[&run].state == RunState::Running)
        .await;

      (task, child, run)
    };

    let (steered, child, _) = running().await;

    orchestrator
      .message(CommandId::generate(), parent, child, "foo".into(), true)
      .await
      .unwrap();

    let (stopped, _, run) = running().await;

    orchestrator.stop(run).await.unwrap();

    let state = fixture
      .wait(|state| {
        [steered, stopped]
          .iter()
          .all(|task| state.tasks()[task].outcome.is_some())
      })
      .await;

    assert_eq!(
      [steered, stopped].map(|task| state.tasks()[&task].outcome.clone()),
      [
        Some(TaskOutcome::Completed {
          result: "bar".into(),
        }),
        Some(TaskOutcome::Cancelled),
      ],
    );
  }

  #[tokio::test]
  async fn delegate_limits() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (parent, _) = delegation(&fixture, "foo", "foo").await;

    let (_, child, _) = delegate(orchestrator, parent, "wait").unwrap();

    let (_, grandchild, _) = delegate(orchestrator, child, "wait").unwrap();

    assert_eq!(
      delegate(orchestrator, grandchild, "wait")
        .unwrap_err()
        .to_string(),
      "threads may delegate at most 2 levels deep",
    );

    for _ in 0..3 {
      delegate(orchestrator, parent, "wait").unwrap();
    }

    assert_eq!(
      delegate(orchestrator, parent, "wait")
        .unwrap_err()
        .to_string(),
      format!("thread `{parent}` already has 4 running tasks"),
    );
  }

  #[tokio::test]
  async fn defaults_rejected() {
    let harness = |name, category| {
      Fixture::harness(
        name,
        &[
          ("FAKE_AGENT_CATEGORY", category),
          ("FAKE_AGENT_REJECT", "baz"),
        ],
      )
    };

    let fixture = Fixture::with_harnesses(vec![
      harness("foo", "bar"),
      harness("bar", "mode"),
    ]);

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let start = async |harness: &str, config: &[&str]| {
      let thread = orchestrator
        .create_thread(CommandId::generate(), project, "foo", None)
        .await
        .unwrap();

      for option in config {
        orchestrator
          .configure(thread, (*option).into(), "baz".into())
          .await
          .unwrap();
      }

      orchestrator
        .start_session(thread, &harness.parse().unwrap())
        .await
        .map(|session| {
          orchestrator.state().borrow().sessions()[&session]
            .options
            .iter()
            .map(|option| option.current.clone())
            .collect::<Vec<String>>()
        })
        .map_err(|error| ErrorChain(&error).to_string())
    };

    assert_eq!(
      start("foo", &["foo", "qux"]).await,
      Ok(vec!["baz".into(), "baz".into()]),
    );

    assert_eq!(
      start("foo", &["foo"]).await,
      Ok(vec!["foo".into(), "foo".into()]),
    );

    assert_eq!(
      start("bar", &["foo"]).await,
      Err(
        "failed to set `foo` to `baz`: agent returned error for \
         `session/set_config_option`: foo"
          .into(),
      ),
    );

    let state = orchestrator.state().borrow().clone();

    assert_eq!(
      state
        .sessions()
        .values()
        .filter(|session| session.state == SessionState::Running)
        .count(),
      2,
    );
  }

  #[tokio::test]
  async fn delegate_mode() {
    let fixture = Fixture::with_harnesses(vec![
      Fixture::harness(
        "foo",
        &[(
          "FAKE_AGENT_MODES",
          r#"{"currentModeId":"default","availableModes":[{"id":"default","name":"Default"},{"id":"plan","name":"Plan"}]}"#,
        )],
      ),
      Fixture::harness(
        "bar",
        &[(
          "FAKE_AGENT_MODES",
          r#"{"currentModeId":"agent","availableModes":[{"id":"read-only","name":"Read-only"},{"id":"agent","name":"Agent"}]}"#,
        )],
      ),
    ]);

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    orchestrator
      .configure_settings(
        [("foo", "default"), ("bar", "read-only")]
          .map(|(harness, mode)| Change {
            key: SettingKey::Option {
              harness: harness.parse().unwrap(),
              option: "mode".into(),
            },
            scope: Scope::Global,
            value: Some(mode.into()),
          })
          .into(),
      )
      .unwrap();

    let other = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    orchestrator
      .start_session(other, &"foo".parse().unwrap())
      .await
      .unwrap();

    let parent = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    orchestrator
      .configure(parent, "mode".into(), "plan".into())
      .await
      .unwrap();

    orchestrator
      .start_session(parent, &"foo".parse().unwrap())
      .await
      .unwrap();

    let agent = orchestrator
      .create_thread(CommandId::generate(), project, "bar", None)
      .await
      .unwrap();

    orchestrator
      .configure(agent, "mode".into(), "agent".into())
      .await
      .unwrap();

    orchestrator
      .start_session(agent, &"bar".parse().unwrap())
      .await
      .unwrap();

    let children = [(parent, "foo"), (parent, "bar"), (agent, "bar")].map(
      |(parent, harness)| {
        let Response::Delegated { thread, .. } = orchestrator
          .delegate(
            CommandId::generate(),
            Delegation {
              harness: harness.parse().unwrap(),
              parent,
              prompt: "foo".into(),
              title: "baz".into(),
              workspace: Workspace::Shared,
            },
          )
          .unwrap()
        else {
          unreachable!()
        };

        thread
      },
    );

    let state = fixture
      .wait(|state| {
        state
          .runs()
          .values()
          .filter(|run| children.contains(&run.thread))
          .all(|run| matches!(run.state, RunState::Completed { .. }))
      })
      .await;

    assert_eq!(
      children.map(|child| {
        state
          .sessions()
          .values()
          .find(|session| session.thread == child)
          .unwrap()
          .options[0]
          .current
          .clone()
      }),
      ["plan", "read-only", "read-only"],
    );
  }

  #[tokio::test]
  async fn acknowledge() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (parent, busy) = delegation(&fixture, "foo", "wait").await;

    let (task, _, _) = delegate(orchestrator, parent, "foo").unwrap();

    let wake = fixture
      .wait(|state| state.tasks()[&task].wake.is_some())
      .await
      .tasks()[&task]
      .wake
      .unwrap();

    orchestrator.acknowledge(task).unwrap();

    orchestrator.cancel(busy).await.unwrap();

    let state = orchestrator.state().borrow().clone();

    assert!(state.tasks()[&task].acknowledged);

    assert_eq!(state.runs()[&wake].state, RunState::Cancelled);
  }

  #[tokio::test]
  async fn cancel_task() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (parent, busy) = delegation(&fixture, "foo", "wait").await;

    let (task, child, run) = delegate(orchestrator, parent, "wait").unwrap();

    let (grandtask, _, grandrun) =
      delegate(orchestrator, child, "wait").unwrap();

    fixture
      .wait(|state| {
        state.runs()[&run].state == RunState::Running
          && state.runs()[&grandrun].state == RunState::Running
      })
      .await;

    orchestrator.cancel_task(task).await.unwrap();

    let state = fixture
      .wait(|state| {
        [run, grandrun]
          .iter()
          .all(|run| state.runs()[run].state != RunState::Running)
      })
      .await;

    assert_eq!(state.runs()[&busy].state, RunState::Running);

    assert_eq!(state.tasks()[&task].parent_run, Some(busy));

    for (task, run) in [(task, run), (grandtask, grandrun)] {
      assert_eq!(state.tasks()[&task].outcome, Some(TaskOutcome::Cancelled));

      assert_eq!(state.tasks()[&task].wake, None);

      assert_eq!(
        state.runs()[&run].state,
        RunState::Completed {
          stop_reason: StopReason::Cancelled,
        },
      );
    }
  }

  #[tokio::test]
  async fn message() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (parent, _) = delegation(&fixture, "foo", "wait").await;

    let (_, child, run) = delegate(orchestrator, parent, "wait").unwrap();

    fixture
      .wait(|state| state.runs()[&run].state == RunState::Running)
      .await;

    let queued = orchestrator
      .message(CommandId::generate(), parent, child, "foo".into(), false)
      .await
      .unwrap();

    assert_eq!(
      orchestrator.state().borrow().runs()[&queued].state,
      RunState::Queued,
    );

    orchestrator
      .message(CommandId::generate(), parent, child, "bar".into(), true)
      .await
      .unwrap();

    let state = fixture
      .wait(|state| state.runs()[&run].state != RunState::Running)
      .await;

    assert_eq!(
      state.runs()[&run].state,
      RunState::Completed {
        stop_reason: StopReason::Cancelled,
      },
    );

    assert_eq!(
      state.runs()[&queued].origin,
      Origin::Agent { thread: parent },
    );

    let idle = orchestrator
      .create_thread(
        CommandId::generate(),
        state.threads()[&parent].project,
        "foo",
        None,
      )
      .await
      .unwrap();

    assert_eq!(
      orchestrator
        .message(CommandId::generate(), parent, idle, "foo".into(), false)
        .await
        .unwrap_err()
        .to_string(),
      format!("thread `{idle}` has not started a session yet"),
    );
  }

  #[tokio::test]
  async fn attachments() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let path = fixture.repository.join("baz");

    let attachment = path.as_str().parse::<Attachment>().unwrap();

    let send = || {
      orchestrator.send(
        CommandId::generate(),
        thread,
        "bar".parse().unwrap(),
        "link".into(),
        vec![attachment.clone()],
        false,
      )
    };

    assert_eq!(
      send().await.unwrap_err().to_string(),
      format!("attachment `{path}` is not a file"),
    );

    std::fs::write(&path, "qux").unwrap();

    let run = send().await.unwrap();

    let state = fixture
      .wait(|state| {
        matches!(state.runs()[&run].state, RunState::Completed { .. })
      })
      .await;

    assert_eq!(state.runs()[&run].attachments, vec![attachment]);

    assert_eq!(
      state.runs()[&run].state,
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
    );

    assert_eq!(
      state.runs()[&run].transcript,
      vec![Item::Message {
        text: format!("file://{path}"),
      }]
      .into(),
    );
  }

  #[tokio::test]
  async fn queue() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let send = |text: &str, interrupt: bool| {
      orchestrator.send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        text.into(),
        Vec::new(),
        interrupt,
      )
    };

    let first = send("wait", false).await.unwrap();

    let second = send("bar", false).await.unwrap();

    let third = send("baz", false).await.unwrap();

    fixture
      .wait(|state| state.runs()[&first].state == RunState::Running)
      .await;

    assert_eq!(
      orchestrator.state().borrow().runs()[&second].state,
      RunState::Queued,
    );

    orchestrator.cancel(second).await.unwrap();

    let fourth = send("wait", true).await.unwrap();

    let state = fixture
      .wait(|state| state.runs()[&fourth].state == RunState::Running)
      .await;

    assert_eq!(
      [first, second, third].map(|run| state.runs()[&run].state.clone()),
      [
        RunState::Completed {
          stop_reason: StopReason::Cancelled,
        },
        RunState::Cancelled,
        RunState::Queued,
      ],
    );

    orchestrator.cancel(fourth).await.unwrap();

    let state = fixture
      .wait(|state| {
        matches!(state.runs()[&third].state, RunState::Completed { .. })
      })
      .await;

    assert_eq!(
      [third, fourth].map(|run| state.runs()[&run].state.clone()),
      [
        RunState::Completed {
          stop_reason: StopReason::EndTurn,
        },
        RunState::Completed {
          stop_reason: StopReason::Cancelled,
        },
      ],
    );
  }

  #[tokio::test]
  async fn force_stop() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let send = |text: &str| {
      orchestrator.send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        text.into(),
        Vec::new(),
        false,
      )
    };

    let first = send("stuck").await.unwrap();

    let second = send("bar").await.unwrap();

    let state = fixture
      .wait(|state| !state.runs()[&first].transcript.items().is_empty())
      .await;

    orchestrator.stop(first).await.unwrap();

    orchestrator
      .end_session(state.runs()[&first].session.unwrap())
      .await
      .unwrap();

    let state = fixture
      .wait(|state| state.runs()[&first].state != RunState::Running)
      .await;

    assert_eq!(
      [first, second].map(|run| state.runs()[&run].state.clone()),
      [
        RunState::Failed {
          message: "session ended".into(),
        },
        RunState::Queued,
      ],
    );

    assert!(state.threads()[&thread].paused);

    orchestrator.resume(CommandId::generate(), thread).unwrap();

    let state = fixture
      .wait(|state| {
        matches!(state.runs()[&second].state, RunState::Completed { .. })
      })
      .await;

    assert_eq!(
      state.runs()[&second].state,
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
    );
  }

  #[tokio::test]
  async fn stop() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let send = |text: &str| {
      orchestrator.send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        text.into(),
        Vec::new(),
        false,
      )
    };

    let stop = async |run: RunId| {
      fixture
        .wait(|state| state.runs()[&run].state == RunState::Running)
        .await;

      orchestrator.stop(run).await.unwrap();

      let paused = orchestrator.state().borrow().threads()[&thread].paused;

      let state = fixture
        .wait(|state| state.runs()[&run].state != RunState::Running)
        .await;

      assert_eq!(
        state.runs()[&run].state,
        RunState::Completed {
          stop_reason: StopReason::Cancelled,
        },
      );

      paused
    };

    let ended = |run: RunId| {
      fixture.wait(move |state| {
        matches!(state.runs()[&run].state, RunState::Completed { .. })
      })
    };

    let first = send("wait").await.unwrap();

    let second = send("bar").await.unwrap();

    assert!(stop(first).await);

    assert_eq!(
      orchestrator.state().borrow().runs()[&second].state,
      RunState::Queued,
    );

    orchestrator.resume(CommandId::generate(), thread).unwrap();

    let state = ended(second).await;

    assert!(!state.threads()[&thread].paused);

    let third = send("wait").await.unwrap();

    let fourth = send("bar").await.unwrap();

    assert!(stop(third).await);

    let fifth = send("bar").await.unwrap();

    let state = ended(fifth).await;

    assert_eq!(
      [second, fourth, fifth].map(|run| state.runs()[&run].state.clone()),
      [const {
        RunState::Completed {
          stop_reason: StopReason::EndTurn,
        }
      }; 3],
    );

    assert!(!state.threads()[&thread].paused);

    let sixth = send("wait").await.unwrap();

    assert!(!stop(sixth).await);

    assert_eq!(
      orchestrator.stop(sixth).await.unwrap_err().to_string(),
      format!("run `{sixth}` is not running"),
    );

    assert_eq!(
      orchestrator
        .resume(CommandId::generate(), thread)
        .unwrap_err()
        .to_string(),
      format!("thread `{thread}` queue is not paused"),
    );
  }

  #[tokio::test]
  async fn steer() {
    let fixture = Fixture::open(
      Pi,
      vec![Harness {
        args: vec![
          "-c".into(),
          include_str!("../../../tests/fake-pi.sh").into(),
          "pi".into(),
        ],
        driver: DriverKind::Pi,
        enabled: true,
        env: BTreeMap::new(),
        exposure: Exposure::Direct,
        instructions: Instructions::Prompt,
        label: "foo".into(),
        name: "foo".parse().unwrap(),
        program: "sh".into(),
        text: None,
        versions: Versions::default(),
      }],
      Timing::default(),
    );

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let send = |text: &str, interrupt: bool| {
      orchestrator.send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        text.into(),
        Vec::new(),
        interrupt,
      )
    };

    let first = send("wait", false).await.unwrap();

    let second = send("bar", false).await.unwrap();

    fixture
      .wait(|state| state.runs()[&first].state == RunState::Running)
      .await;

    let third = send("wait", true).await.unwrap();

    let state = fixture
      .wait(|state| state.runs()[&third].state == RunState::Running)
      .await;

    assert_eq!(
      [first, second].map(|run| {
        (
          state.runs()[&run].state.clone(),
          state.runs()[&run].transcript.clone(),
        )
      }),
      [
        (
          RunState::Completed {
            stop_reason: StopReason::EndTurn,
          },
          vec![Item::Message {
            text: "wait".into(),
          }]
          .into(),
        ),
        (RunState::Queued, Transcript::default()),
      ],
    );

    orchestrator.cancel(third).await.unwrap();

    let state = fixture
      .wait(|state| {
        matches!(state.runs()[&second].state, RunState::Completed { .. })
      })
      .await;

    assert_eq!(
      [second, third].map(|run| state.runs()[&run].state.clone()),
      [
        RunState::Completed {
          stop_reason: StopReason::EndTurn,
        },
        RunState::Completed {
          stop_reason: StopReason::Cancelled,
        },
      ],
    );
  }

  #[test]
  fn history() {
    let project = ProjectId::generate();

    let thread = ThreadId::generate();

    let session = SessionId::generate();

    let mut state = State::default();

    assert_eq!(Orchestrator::history(&state, thread), None);

    for event in [
      Event::ProjectCreated {
        id: project,
        name: "foo".into(),
        root: "/foo".into(),
      },
      Event::ThreadCreated {
        id: thread,
        parent: None,
        pending: false,
        project,
        title: "foo".into(),
        worktree: "/foo".into(),
      },
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: "foo".parse().unwrap(),
        id: session,
        native: None,
        thread,
      },
    ] {
      state.apply(&event).unwrap();
    }

    for (prompt, reply) in [("foo", "bar"), ("baz", "qux")] {
      let run = RunId::generate();

      for event in [
        Event::RunStarted {
          id: run,
          prompt: prompt.into(),
          session,
        },
        Event::RunCompleted {
          id: run,
          stop_reason: StopReason::EndTurn,
          transcript: vec![
            Item::Thought { text: "bob".into() },
            Item::Message { text: reply.into() },
          ]
          .into(),
        },
      ] {
        state.apply(&event).unwrap();
      }
    }

    state
      .apply(&Event::RunQueued {
        attachments: Vec::new(),
        id: RunId::generate(),
        origin: Origin::User,
        prompt: "bob".into(),
        steer: false,
        thread,
      })
      .unwrap();

    assert_eq!(
      Orchestrator::history(&state, thread).unwrap(),
      "This conversation continues from an earlier session that could not \
       be resumed. The conversation so far:\n\nUser: foo\n\nAssistant: \
       bar\n\nUser: baz\n\nAssistant: qux\n\nContinue from here.",
    );
  }

  #[tokio::test]
  async fn harness_locked() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    orchestrator
      .start_session(thread, &"foo".parse().unwrap())
      .await
      .unwrap();

    assert_eq!(
      orchestrator
        .send(
          CommandId::generate(),
          thread,
          "bar".parse().unwrap(),
          "baz".into(),
          Vec::new(),
          false,
        )
        .await
        .unwrap_err()
        .to_string(),
      format!("thread `{thread}` uses harness `foo`"),
    );
  }

  #[tokio::test]
  async fn expire() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let session = orchestrator
      .start_session(thread, &"foo".parse().unwrap())
      .await
      .unwrap();

    let run = fixture.prompt(session, "expire");

    let state = fixture
      .wait(|state| state.runs()[&run].state != RunState::Running)
      .await;

    assert_eq!(
      state
        .approvals()
        .values()
        .map(|approval| approval.state.clone())
        .collect::<Vec<ApprovalState>>(),
      [ApprovalState::Expired {
        reason: "turn ended".into(),
      }],
    );
  }

  #[tokio::test]
  async fn title() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let send = async |title: &str, prompt: &str| {
      let thread = orchestrator
        .create_thread(CommandId::generate(), project, title, None)
        .await
        .unwrap();

      orchestrator
        .send(
          CommandId::generate(),
          thread,
          "foo".parse().unwrap(),
          prompt.into(),
          Vec::new(),
          false,
        )
        .await
        .unwrap();

      thread
    };

    let configure = |value| {
      orchestrator
        .configure_settings(vec![Change {
          key: SettingKey::Titles,
          scope: Scope::Global,
          value,
        }])
        .unwrap();
    };

    let failed = send("fail", "fail").await;

    let explicit = send("foo", "bar").await;

    configure(Some(SettingValue::Bool(false)));

    let off = send("baz", "baz").await;

    configure(None);

    let titled = send("wait", "wait").await;

    let state = fixture
      .wait(|state| state.threads()[&titled].title == "Foo bar")
      .await;

    assert_eq!(
      [failed, explicit, off]
        .map(|thread| state.threads()[&thread].title.clone()),
      ["fail", "foo", "baz"],
    );
  }

  #[tokio::test]
  async fn tools() {
    #[derive(Default)]
    struct Recorder(
      Mutex<Vec<(&'static str, SessionId)>>,
      Mutex<Option<(Orchestrator, ThreadId)>>,
    );

    impl ToolServer for Recorder {
      fn issue(
        &self,
        _project: ProjectId,
        _thread: ThreadId,
        session: SessionId,
        _harness: &Harness,
      ) -> Mcp {
        self.0.lock().unwrap().push(("issue", session));

        if let Some((orchestrator, thread)) = self.1.lock().unwrap().take() {
          assert!(matches!(
            std::pin::pin!(
              orchestrator.close_thread(CommandId::generate(), thread)
            )
            .poll(&mut std::task::Context::from_waker(
              std::task::Waker::noop()
            )),
            std::task::Poll::Ready(Ok(())),
          ));
        }

        Mcp {
          bridge: "foo".into(),
          instructions: "qux".into(),
          token: "bar".into(),
          url: "baz".into(),
        }
      }

      fn revoke(&self, session: SessionId) {
        self.0.lock().unwrap().push(("revoke", session));
      }
    }

    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let recorder = Arc::new(Recorder::default());

    orchestrator.serve_tools(recorder.clone());

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let session = orchestrator
      .start_session(thread, &"bar".parse().unwrap())
      .await
      .unwrap();

    orchestrator.end_session(session).await.unwrap();

    assert_eq!(
      *recorder.0.lock().unwrap(),
      [("issue", session), ("revoke", session)],
    );

    recorder.0.lock().unwrap().clear();

    *recorder.1.lock().unwrap() = Some((orchestrator.clone(), thread));

    assert_eq!(
      orchestrator
        .start_session(thread, &"bar".parse().unwrap())
        .await
        .unwrap_err()
        .to_string(),
      format!("thread `{thread}` is closed"),
    );

    let records = recorder.0.lock().unwrap().clone();

    assert_eq!(records, [("issue", records[0].1), ("revoke", records[0].1)]);
  }

  #[tokio::test]
  async fn commands() {
    let fixture = Fixture::default();

    let (thread, run) = delegation(&fixture, "foo", "commands").await;

    let state = fixture
      .wait(|state| state.runs()[&run].state != RunState::Running)
      .await;

    assert_eq!(
      state
        .sessions()
        .values()
        .find(|session| session.thread == thread)
        .unwrap()
        .commands,
      [SlashCommand {
        description: "bar".into(),
        hint: None,
        name: "foo".into(),
      }],
    );
  }

  #[tokio::test]
  async fn usage() {
    let fixture = Fixture::default();

    let (_, run) = delegation(&fixture, "foo", "usage 0.5").await;

    let state = fixture
      .wait(|state| state.runs()[&run].state != RunState::Running)
      .await;

    assert_eq!(
      state
        .usage()
        .iter()
        .map(|entry| (
          entry.harness.to_string(),
          entry.run,
          entry.usage.clone()
        ))
        .collect::<Vec<(String, RunId, Usage)>>(),
      [(
        "foo".into(),
        run,
        Usage {
          context: Some(ContextWindow {
            size: 200_000,
            used: 53_000,
          }),
          cost: Some(Cost {
            amount: 0.5,
            currency: "USD".into(),
          }),
          model: Some("foo".into()),
          tokens: Tokens {
            cache_read: 8,
            cache_write: 16,
            input: 2,
            output: 4,
            reasoning: 0,
          },
        },
      )],
    );
  }

  #[tokio::test]
  async fn quota() {
    let fixture = Fixture::default();

    let (_, run) = delegation(&fixture, "foo", "quota").await;

    let state = fixture
      .wait(|state| state.runs()[&run].state != RunState::Running)
      .await;

    let quota = |used: f64| Quota {
      pools: vec![QuotaPool {
        description: None,
        id: "foo".into(),
        label: Some("Foo".into()),
        meters: vec![QuotaMeter {
          id: "bar".into(),
          label: Some("Bar".into()),
          remaining: None,
          resets: Some(Timestamp::from(1_798_225_200_000)),
          unit: None,
          used: Some(used),
          window: Some(5 * 60 * 60),
        }],
        state: None,
      }],
    };

    assert_eq!(
      state
        .quotas()
        .iter()
        .map(|(harness, entry)| (harness.to_string(), entry.quota.clone()))
        .collect::<Vec<(String, Quota)>>(),
      [("foo".into(), quota(2.0))],
    );

    assert_eq!(
      fixture
        .orchestrator
        .subscribe(0)
        .unwrap()
        .records
        .into_iter()
        .filter_map(|record| match record.event {
          Event::QuotaUpdated { quota, .. } => Some(quota),
          _ => None,
        })
        .collect::<Vec<Quota>>(),
      [quota(1.0), quota(2.0)],
    );
  }

  #[tokio::test]
  async fn configure() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    orchestrator
      .configure(thread, "foo".into(), "baz".into())
      .await
      .unwrap();

    let session = orchestrator
      .start_session(thread, &"foo".parse().unwrap())
      .await
      .unwrap();

    let state = orchestrator.state().borrow().clone();

    assert_eq!(
      state.threads()[&thread].config,
      [("foo".into(), "baz".into())].into(),
    );

    assert_eq!(
      state.sessions()[&session].options,
      [ConfigOption {
        category: None,
        current: "baz".into(),
        id: "foo".into(),
        name: "bar".into(),
        values: vec![
          ConfigValue {
            name: "Foo".into(),
            value: "foo".into(),
          },
          ConfigValue {
            name: "Baz".into(),
            value: "baz".into(),
          },
        ],
      }],
    );

    let plain = orchestrator
      .create_thread(
        CommandId::generate(),
        state.threads()[&thread].project,
        "bar",
        None,
      )
      .await
      .unwrap();

    let other = orchestrator
      .start_session(plain, &"foo".parse().unwrap())
      .await
      .unwrap();

    assert_eq!(
      orchestrator.state().borrow().sessions()[&other].options[0].current,
      "foo",
    );

    fixture.prompt(session, "config");

    fixture
      .wait(|state| state.sessions()[&session].options[0].current == "foo")
      .await;
  }

  #[tokio::test]
  async fn configure_while_starting() {
    let fixture = Fixture::with_harnesses(vec![Fixture::harness(
      "foo",
      &[("FAKE_AGENT_REJECT", "bar")],
    )]);

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    for option in ["foo", "qux"] {
      orchestrator
        .configure(thread, option.into(), "baz".into())
        .await
        .unwrap();
    }

    let harness = "foo".parse::<HarnessName>().unwrap();

    let (session, ()) =
      tokio::join!(orchestrator.start_session(thread, &harness), async {
        fixture.wait(|state| !state.sessions().is_empty()).await;

        orchestrator
          .append(Event::ThreadConfigured {
            id: thread,
            option: "foo".into(),
            value: "foo".into(),
          })
          .unwrap();
      });

    assert_eq!(
      orchestrator.state().borrow().sessions()[&session.unwrap()]
        .options
        .iter()
        .map(|option| (option.id.as_str(), option.current.as_str()))
        .collect::<Vec<(&str, &str)>>(),
      [("qux", "baz"), ("foo", "foo")],
    );
  }

  #[tokio::test]
  async fn crash() {
    let fixture = Fixture::default();

    let (thread, run) = delegation(&fixture, "foo", "crash").await;

    let queued = fixture
      .orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "baz".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    let state = fixture
      .wait(|state| {
        !state.runs()[&run].state.is_active()
          && !state.runs()[&queued].state.is_active()
      })
      .await;

    assert_eq!(
      state.runs()[&queued].state,
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
    );

    assert_eq!(
      state.sessions()[&state.runs()[&run].session.unwrap()].state,
      SessionState::Ended,
    );

    assert_eq!(
      state.runs()[&run].state,
      RunState::Failed {
        message: "session ended".into(),
      },
    );

    assert_eq!(
      state.runs()[&run].transcript,
      vec![Item::Message { text: "bar".into() }].into(),
    );
  }

  #[tokio::test]
  async fn reprobe() {
    let fixture = Fixture::default();

    let harness = "foo".parse::<HarnessName>().unwrap();

    fixture.orchestrator.unauthenticated(&harness).unwrap();

    delegation(&fixture, "foo", "foo").await;

    fixture
      .wait(|state| state.harnesses()[&harness].status == ProbeStatus::Ready)
      .await;
  }

  #[tokio::test]
  async fn resume() {
    let fixture = Fixture::default();

    let dir = TempDir::new().unwrap();

    let orchestrator = Orchestrator::open(
      Utf8Path::from_path(dir.path()).unwrap(),
      mikage_provider_acp::Acp,
      vec![Fixture::harness(
        "foo",
        &[(
          "FAKE_AGENT_INITIALIZE",
          r#"{"protocolVersion":1,"agentCapabilities":{"loadSession":true}}"#,
        )],
      )],
      Timing::default(),
    )
    .unwrap();

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let mut threads = Vec::new();

    for _ in 0..2 {
      threads.push(
        orchestrator
          .create_thread(CommandId::generate(), project, "foo", None)
          .await
          .unwrap(),
      );
    }

    let harness = "foo".parse::<HarnessName>().unwrap();

    let first = orchestrator
      .start_session(threads[0], &harness)
      .await
      .unwrap();

    let used = async |text: &str| {
      let run = orchestrator
        .send(
          CommandId::generate(),
          threads[0],
          harness.clone(),
          text.into(),
          Vec::new(),
          false,
        )
        .await
        .unwrap();

      let state = orchestrator
        .state()
        .wait_for(|state| !state.runs()[&run].state.is_active())
        .await
        .unwrap()
        .clone();

      state.usage().last().unwrap().usage.cost.clone()
    };

    let cost = |amount| {
      Some(Cost {
        amount,
        currency: "USD".into(),
      })
    };

    assert_eq!(used("usage 0.5").await, cost(0.5));

    assert_eq!(used("usage 0.75").await, cost(0.25));

    orchestrator.end_session(first).await.unwrap();

    assert_eq!(used("usage 1").await, cost(0.25));

    let resumed = orchestrator.live(threads[0]).unwrap();

    orchestrator.end_session(resumed).await.unwrap();

    let other = orchestrator
      .start_session(threads[1], &harness)
      .await
      .unwrap();

    let second = orchestrator
      .start_session(threads[0], &harness)
      .await
      .unwrap();

    let state = orchestrator.state().borrow().clone();

    assert_eq!(
      state.sessions()[&second].native,
      state.sessions()[&first].native,
    );

    assert_ne!(
      state.sessions()[&other].native,
      state.sessions()[&first].native,
    );
  }

  #[tokio::test]
  async fn replay() {
    let fixture = Fixture::default();

    delegation(&fixture, "foo", "foo").await;

    let (live, replayed) = fixture.orchestrator.replay();

    assert_eq!(replayed.threads().len(), 1);

    assert_eq!(replayed, live);
  }

  #[tokio::test]
  async fn retry() {
    let fixture = Fixture::new(Timing {
      backoff: Duration::from_millis(1),
      ..Timing::default()
    });

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    std::fs::remove_dir_all(&fixture.repository).unwrap();

    let command = CommandId::generate();

    let thread = orchestrator
      .create_thread(command, project, "foo", None)
      .await
      .unwrap();

    let state = fixture
      .wait(|state| !state.threads()[&thread].worktree_state.pending())
      .await;

    assert_eq!(
      orchestrator
        .0
        .store
        .lock()
        .unwrap()
        .attempts(command)
        .unwrap(),
      [Timing::ATTEMPTS - 1],
    );

    assert_eq!(
      state.threads()[&thread].worktree_state,
      WorktreeState::Failed {
        message: format!(
          "failed to open git repository: \"{0}\" does not appear to be a git \
           repository: Could not retrieve metadata of \"{0}\": No such file \
           or directory (os error 2)",
          fixture.repository,
        ),
      },
    );
  }

  #[tokio::test]
  async fn stream_flushes_new_items() {
    let fixture = Fixture::new(Timing {
      flush: Duration::from_hours(1),
      ..Timing::default()
    });

    let (thread, _) = delegation(&fixture, "foo", "foo").await;

    let run = fixture
      .orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "wait".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    let state = fixture
      .wait(|state| !state.runs()[&run].transcript.items().is_empty())
      .await;

    assert_eq!(
      state.runs()[&run].transcript,
      vec![Item::Message {
        text: "wait".into(),
      }]
      .into(),
    );
  }

  #[tokio::test]
  async fn stream_flushes_growing_items() {
    let fixture = Fixture::new(Timing {
      flush: Duration::from_millis(1),
      ..Timing::default()
    });

    let orchestrator = &fixture.orchestrator;

    let (thread, _) = delegation(&fixture, "foo", "foo").await;

    let run = orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "wait".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    let state = fixture
      .wait(|state| !state.runs()[&run].transcript.items().is_empty())
      .await;

    let session = state.runs()[&run].session.unwrap();

    for (run, text) in [(RunId::generate(), "bar"), (run, "foo")] {
      orchestrator.stream(
        session,
        run,
        AgentEvent::MessageChunk { text: text.into() },
      );
    }

    let transcript = vec![Item::Message {
      text: "waitfoo".into(),
    }]
    .into();

    fixture
      .wait(|state| state.runs()[&run].transcript == transcript)
      .await;
  }

  #[tokio::test]
  async fn generator() {
    let fixture = Fixture::default();

    let (thread, _) = delegation(&fixture, "foo", "foo").await;

    let state = fixture.orchestrator.state().borrow().clone();

    let thread = Thread {
      harness: Some("bar".parse().unwrap()),
      ..state.threads()[&thread].clone()
    };

    assert_eq!(
      fixture
        .orchestrator
        .0
        .harnesses
        .generator(state.settings(), &thread)
        .unwrap()
        .name,
      thread.harness.unwrap(),
    );
  }

  #[tokio::test]
  async fn setup_runs_again() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let id = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    let Thread { worktree, .. } = fixture
      .wait(|state| state.threads()[&id].worktree_state == WorktreeState::Ready)
      .await
      .threads()[&id]
      .clone();

    std::fs::write(
      worktree.join("mikage.toml"),
      r#"setup = ["echo foo >> bar"]"#,
    )
    .unwrap();

    orchestrator.append(Event::ThreadClosed { id }).unwrap();

    let add = async |event| {
      orchestrator.append(event).unwrap();

      let thread = orchestrator.thread(id).unwrap();

      orchestrator
        .add_worktree(id, &thread, None, None)
        .await
        .unwrap();

      std::fs::read_to_string(worktree.join("bar")).ok()
    };

    assert_eq!(add(Event::ThreadReopened { id }).await, None);

    assert_eq!(
      add(Event::WorktreeSetup {
        command: "foo".into(),
        thread: id,
      })
      .await,
      Some("foo\n".into()),
    );
  }

  #[tokio::test]
  async fn wait_task() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (parent, _) = delegation(&fixture, "foo", "foo").await;

    let (waiting, _, _) = delegate(orchestrator, parent, "wait").unwrap();

    assert!(
      !orchestrator
        .wait_task(waiting, Duration::ZERO)
        .await
        .unwrap()
    );

    let (done, _, _) = delegate(orchestrator, parent, "foo").unwrap();

    let (finished, expired) = tokio::join!(
      orchestrator.wait_task(done, Duration::from_secs(5)),
      orchestrator.wait_task(done, Duration::ZERO),
    );

    assert!(finished.unwrap());

    assert!(!expired.unwrap());

    assert_eq!(*orchestrator.0.waiting.lock().unwrap(), []);

    let task = orchestrator.state().borrow().tasks()[&done].clone();

    assert!(task.acknowledged);

    assert_eq!(task.wake, None);
  }

  fn crashing<F: Future<Output = ()> + Send + 'static>(
    command: impl Fn(Orchestrator, ThreadId) -> F,
    settled: impl Fn(&State, ThreadId) -> bool,
    check: impl Fn(&State, ThreadId),
  ) {
    fn block_on<T>(future: impl Future<Output = T>) -> T {
      tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(future)
    }

    let open = |data: &Utf8Path| {
      Orchestrator::open(
        data,
        Acp,
        Vec::new(),
        Timing {
          poll: Duration::from_millis(10),
          ..Timing::default()
        },
      )
      .unwrap()
    };

    let writes = (0..u64::from(u8::MAX))
      .find(|writes| {
        let dir = TempDir::new().unwrap();

        let root =
          Utf8PathBuf::try_from(dir.path().canonicalize().unwrap()).unwrap();

        let (data, repository) = (root.join("data"), root.join("repository"));

        git(&root, &["init", "--quiet", "repository"]);

        for (key, value) in [
          ("user.name", "foo"),
          ("user.email", "foo@bar"),
          ("commit.gpgsign", "false"),
        ] {
          git(&repository, &["config", key, value]);
        }

        std::fs::write(repository.join(".git/info/exclude"), "baz").unwrap();

        std::fs::write(
          repository.join("mikage.toml"),
          "setup = [\"touch baz\"]",
        )
        .unwrap();

        git(&repository, &["add", "mikage.toml"]);

        committed(&repository);

        let (thread, finished) = block_on(async {
          let orchestrator = open(&data);

          let project = orchestrator.open_project(&repository).await.unwrap();

          let thread = orchestrator
            .create_thread(CommandId::generate(), project, "foo", None)
            .await
            .unwrap();

          orchestrator
            .state()
            .wait_for(|state| {
              state.threads()[&thread].worktree_state == WorktreeState::Ready
            })
            .await
            .unwrap();

          orchestrator
            .0
            .fuse
            .store(*writes, std::sync::atomic::Ordering::Relaxed);

          let command = tokio::spawn(command(orchestrator.clone(), thread));

          let finish = async {
            if command.await.is_err() {
              std::future::pending::<()>().await;
            }

            orchestrator
              .state()
              .wait_for(|state| settled(state, thread))
              .await
              .unwrap();
          };

          tokio::select! {
            biased;
            _ = orchestrator.failed() => (thread, false),
            () = finish => (thread, true),
          }
        });

        let state = block_on(async {
          open(&data)
            .state()
            .wait_for(|state| settled(state, thread))
            .await
            .unwrap()
            .clone()
        });

        let Thread {
          state: open,
          worktree,
          worktree_state,
          ..
        } = &state.threads()[&thread];

        if *open == ThreadState::Open {
          assert_eq!(
            worktree.join("baz").exists(),
            *worktree_state == WorktreeState::Ready,
          );
        }

        check(&state, thread);

        finished
      })
      .unwrap();

    assert!(writes > 1);
  }

  #[test]
  fn crash_cleanup() {
    crashing(
      |orchestrator, thread| async move {
        orchestrator
          .append(Event::SettingChanged {
            key: SettingKey::DeleteUnchanged,
            scope: Scope::Global,
            value: Some(SettingKey::DeleteUnchanged.value("true")),
          })
          .unwrap();

        orchestrator.archive_thread(thread, true).unwrap();

        orchestrator.clean(CommandId::generate()).await.unwrap();
      },
      |state, _| state.cleanup().is_none_or(Cleanup::done),
      |_, _| {},
    );
  }

  #[test]
  fn crash_reopen() {
    crashing(
      |orchestrator, thread| async move {
        orchestrator
          .close_thread(CommandId::generate(), thread)
          .await
          .unwrap();

        orchestrator
          .reopen_thread(CommandId::generate(), thread)
          .unwrap();
      },
      |state, thread| !state.threads()[&thread].worktree_state.pending(),
      |_, _| {},
    );
  }

  #[test]
  fn crash_commit() {
    crashing(
      |orchestrator, thread| async move {
        std::fs::write(
          orchestrator.thread(thread).unwrap().worktree.join("foo"),
          "bar",
        )
        .unwrap();

        orchestrator
          .commit_changes(
            CommandId::generate(),
            thread,
            Some("bar"),
            Publish::Commit,
          )
          .unwrap();
      },
      |state, thread| {
        !matches!(
          state.threads()[&thread].commit,
          Some(CommitState::Committing { .. }),
        )
      },
      |state, thread| {
        let Thread {
          commit, worktree, ..
        } = &state.threads()[&thread];

        assert_eq!(
          *commit,
          (git(worktree, &["log", "--format=%s"]) == "bar\nfoo").then(|| {
            CommitState::Committed {
              commit: git(worktree, &["rev-parse", "HEAD"]),
              pushed: false,
            }
          }),
        );
      },
    );
  }

  #[tokio::test]
  async fn lease() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (thread, _) = delegation(&fixture, "foo", "wake hold").await;

    fixture.wait(|state| state.running(thread).is_none()).await;

    orchestrator
      .configure(thread, "foo".into(), "baz".into())
      .await
      .unwrap();

    let (woken, _) = fixture
      .wait(|state| state.running(thread).is_some())
      .await
      .running(thread)
      .map(|(id, run)| (id, run.clone()))
      .unwrap();

    tokio::select! {
      biased;
      _ = orchestrator.lease(thread) => panic!("leased a running worktree"),
      () = std::future::ready(()) => {}
    }

    assert_eq!(
      orchestrator
        .start(
          orchestrator.live(thread).unwrap(),
          RunId::generate(),
          "foo",
          Vec::new(),
        )
        .unwrap(),
      Start::Busy,
    );

    orchestrator.cancel(woken).await.unwrap();

    let lease = orchestrator.lease(thread).await.unwrap();

    assert_eq!(
      orchestrator
        .start(
          orchestrator.live(thread).unwrap(),
          RunId::generate(),
          "foo",
          Vec::new(),
        )
        .unwrap(),
      Start::Leased(lease.path().into()),
    );

    let run = orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "foo".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    drop(lease);

    fixture
      .wait(|state| !state.runs()[&run].state.is_active())
      .await;
  }

  #[tokio::test]
  async fn leftovers() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (thread, run) = delegation(&fixture, "foo", "echo").await;

    fixture
      .wait(|state| !state.runs()[&run].state.is_active())
      .await;

    let worktree = orchestrator.thread(thread).unwrap().worktree;

    std::fs::remove_file(worktree.join(".git")).unwrap();
    std::fs::write(worktree.join("foo"), "").unwrap();

    orchestrator
      .close_thread(CommandId::generate(), thread)
      .await
      .unwrap();

    fixture.wait(|_| !worktree.exists()).await;

    std::fs::create_dir(&worktree).unwrap();
    std::fs::write(worktree.join("bar"), "").unwrap();

    orchestrator
      .reopen_thread(CommandId::generate(), thread)
      .unwrap();

    let state = fixture
      .wait(|state| !state.threads()[&thread].worktree_state.pending())
      .await;

    assert_eq!(
      state.threads()[&thread].worktree_state,
      WorktreeState::Ready,
    );

    let kept = std::fs::read_dir(worktree.parent().unwrap())
      .unwrap()
      .map(|entry| entry.unwrap().path())
      .filter(|path| *path != worktree)
      .flat_map(|path| std::fs::read_dir(path).unwrap())
      .map(|entry| entry.unwrap().file_name().into_string().unwrap())
      .collect::<BTreeSet<String>>();

    assert_eq!(kept, ["bar".into(), "foo".into()].into());
  }

  #[tokio::test]
  async fn wake() {
    async fn woken(fixture: &Fixture, thread: ThreadId) -> RunId {
      let before = fixture
        .wait(|state| state.running(thread).is_none())
        .await
        .last_run(thread)
        .unwrap()
        .0;

      fixture
        .orchestrator
        .configure(thread, "foo".into(), "baz".into())
        .await
        .unwrap();

      fixture
        .wait(|state| state.last_run(thread).unwrap().0 != before)
        .await
        .last_run(thread)
        .unwrap()
        .0
    }

    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let (thread, first) = delegation(&fixture, "foo", "wake").await;

    fixture
      .wait(|state| {
        state.running(thread).is_none()
          && state
            .jobs(thread)
            .is_some_and(|(_, jobs)| jobs[0].title == "baz")
      })
      .await;

    let run = woken(&fixture, thread).await;

    let state = fixture
      .wait(|state| state.runs()[&run].state != RunState::Running)
      .await;

    assert_eq!(state.jobs(thread), None);

    let actual = state.runs()[&run].clone();

    assert_eq!(
      actual,
      Run {
        changes: vec![FileChange {
          additions: 1,
          deletions: 0,
          path: "foo".into(),
        }],
        checkpoint: state.runs()[&first].end.clone(),
        end: actual.end.clone(),
        origin: Origin::Harness,
        session: state.runs()[&first].session,
        state: RunState::Completed {
          stop_reason: StopReason::EndTurn,
        },
        transcript: vec![
          Item::ToolCall {
            detail: ToolDetail {
              kind: ToolKind::Read,
              ..ToolDetail::default()
            },
            id: "foo".into(),
            status: ToolCallStatus::Completed,
            title: "Read foo".into(),
          },
          Item::Message {
            text: "woken".into(),
          },
        ]
        .into(),
        ..Run::queued(thread, "baz".into())
      },
    );

    let send = async |prompt: &str| {
      orchestrator
        .send(
          CommandId::generate(),
          thread,
          "foo".parse().unwrap(),
          prompt.into(),
          Vec::new(),
          false,
        )
        .await
        .unwrap()
    };

    let hold = send("wake hold").await;

    fixture
      .wait(|state| !state.runs()[&hold].state.is_active())
      .await;

    let cancelled = RunId::generate();

    for event in [
      Event::RunQueued {
        attachments: Vec::new(),
        id: cancelled,
        origin: Origin::User,
        prompt: "foo".into(),
        steer: false,
        thread,
      },
      Event::RunCancelled { id: cancelled },
    ] {
      orchestrator.append(event).unwrap();
    }

    let run = woken(&fixture, thread).await;

    let next = send("foo").await;

    orchestrator.cancel(run).await.unwrap();

    let state = fixture
      .wait(|state| !state.runs()[&next].state.is_active())
      .await;

    assert_eq!(
      [run, next].map(|run| state.runs()[&run].state.clone()),
      [StopReason::Cancelled, StopReason::EndTurn]
        .map(|stop_reason| RunState::Completed { stop_reason }),
    );

    assert_eq!(state.runs()[&run].checkpoint, state.runs()[&hold].end);
  }

  #[tokio::test]
  async fn remove_project() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let scratch = orchestrator.open_scratch().await.unwrap();

    orchestrator
      .remove_project(CommandId::generate(), scratch, false)
      .await
      .unwrap();

    let scratch = orchestrator.open_scratch().await.unwrap();

    let kept = orchestrator
      .create_thread(CommandId::generate(), scratch, "baz", None)
      .await
      .unwrap();

    fixture
      .wait(|state| {
        state.threads()[&kept].worktree_state == WorktreeState::Ready
      })
      .await;

    let running = orchestrator
      .start_session(kept, &"foo".parse().unwrap())
      .await
      .unwrap();

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let thread = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    let worktree = fixture
      .wait(|state| {
        state.threads()[&thread].worktree_state == WorktreeState::Ready
      })
      .await
      .threads()[&thread]
      .worktree
      .clone();

    let shared = ThreadId::generate();

    orchestrator
      .append(Event::ThreadCreated {
        id: shared,
        parent: None,
        pending: false,
        project,
        title: "bar".into(),
        worktree,
      })
      .unwrap();

    orchestrator
      .create_automation(CommandId::generate(), spec(project, every(60)), None)
      .unwrap();

    let session = orchestrator
      .start_session(thread, &"foo".parse().unwrap())
      .await
      .unwrap();

    orchestrator
      .start_session(shared, &"foo".parse().unwrap())
      .await
      .unwrap();

    let run = fixture.prompt(session, "wait");

    fixture
      .wait(|state| state.runs()[&run].state == RunState::Running)
      .await;

    assert_eq!(
      orchestrator
        .remove_project(CommandId::generate(), project, false)
        .await
        .unwrap_err()
        .to_string(),
      format!(
        "project `{project}` has threads or automations: remove it with \
         force to delete them"
      ),
    );

    assert_eq!(
      orchestrator
        .remove_project(CommandId::generate(), project, true)
        .await
        .unwrap_err()
        .to_string(),
      format!("thread `{thread}` has a running run"),
    );

    orchestrator.cancel(run).await.unwrap();

    fixture
      .wait(|state| state.runs()[&run].state != RunState::Running)
      .await;

    orchestrator.append(Event::QueuePaused { thread }).unwrap();

    orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "foo".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    let command = CommandId::generate();

    let (removed, created) = tokio::join!(
      orchestrator.remove_project(command, project, true),
      orchestrator.create_thread(CommandId::generate(), project, "bar", None),
    );

    removed.unwrap();

    created.unwrap();

    let state = orchestrator.state().borrow().clone();

    assert_eq!(
      (
        state.automations().len(),
        state.projects().keys().copied().collect::<Vec<ProjectId>>(),
        state.runs().len(),
        state
          .sessions()
          .iter()
          .map(|(id, session)| (*id, session.state))
          .collect::<Vec<(SessionId, SessionState)>>(),
        state.threads().keys().copied().collect::<Vec<ThreadId>>(),
      ),
      (
        0,
        vec![scratch],
        0,
        vec![(running, SessionState::Running)],
        vec![kept],
      ),
    );

    assert_eq!(
      orchestrator
        .0
        .store
        .lock()
        .unwrap()
        .attempts(command)
        .unwrap()
        .len(),
      3,
    );
  }

  #[tokio::test]
  async fn rename_and_pin() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    orchestrator.rename_thread(thread, " bar ").unwrap();

    assert_eq!(
      orchestrator
        .rename_thread(thread, "")
        .unwrap_err()
        .to_string(),
      format!("thread `{thread}` title is empty"),
    );

    orchestrator.pin_thread(thread, true).unwrap();

    let state = orchestrator.state().borrow().clone();

    assert_eq!(state.threads()[&thread].title, "bar");

    assert!(state.threads()[&thread].pinned);

    orchestrator.pin_thread(thread, false).unwrap();

    assert!(!orchestrator.state().borrow().threads()[&thread].pinned);
  }

  #[tokio::test]
  async fn snooze() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let until = Timestamp::now() + Duration::from_hours(1);

    orchestrator.snooze_thread(thread, Some(until)).unwrap();

    orchestrator.tick(until - Duration::from_millis(1));

    assert_eq!(
      orchestrator.state().borrow().threads()[&thread].snoozed,
      Some(until),
    );

    orchestrator.tick(until);

    assert_eq!(
      orchestrator.state().borrow().threads()[&thread].snoozed,
      None
    );

    orchestrator.archive_thread(thread, true).unwrap();

    assert!(orchestrator.state().borrow().threads()[&thread].archived);
  }

  fn spec(project: ProjectId, schedule: Schedule) -> AutomationSpec {
    AutomationSpec {
      config: BTreeMap::new(),
      harness: "foo".parse().unwrap(),
      project,
      prompt: "bar".into(),
      schedule,
      title: "baz".into(),
    }
  }

  fn every(minutes: u32) -> Schedule {
    Schedule::Interval {
      minutes: minutes.try_into().unwrap(),
    }
  }

  #[tokio::test]
  async fn automation() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let command = CommandId::generate();

    let configured = AutomationSpec {
      config: [("foo".into(), "baz".into())].into(),
      ..spec(project, every(1))
    };

    let home = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    let id = orchestrator
      .create_automation(command, configured.clone(), Some(home))
      .unwrap();

    assert_eq!(
      orchestrator
        .execute(
          Some(command),
          Command::CreateAutomation {
            spec: configured,
            thread: Some(home),
          },
        )
        .await
        .unwrap(),
      Response::AutomationCreated { automation: id },
    );

    let open = || {
      orchestrator
        .open_automation(CommandId::generate(), id)
        .unwrap()
    };

    assert_eq!(open(), home);

    orchestrator
      .close_thread(CommandId::generate(), home)
      .await
      .unwrap();

    let thread = open();

    assert_ne!(thread, home);

    assert_eq!(open(), thread);

    let due = orchestrator.state().borrow().automations()[&id]
      .next
      .unwrap();

    orchestrator.tick(due);

    let state = orchestrator.state().borrow().clone();

    let automation = &state.automations()[&id];

    assert_eq!(automation.next, Some(due + Duration::from_mins(1)));

    let [run] = automation.runs[..] else {
      panic!("expected one run, got {:?}", automation.runs);
    };

    assert_eq!(state.runs()[&run].thread, thread);

    assert_eq!(state.threads()[&thread].title, "baz");

    assert_eq!(
      state.threads()[&thread].config,
      [("foo".into(), "baz".into())].into(),
    );

    assert_eq!(
      state.runs()[&run].origin,
      Origin::Automation { automation: id }
    );

    let (other, second) = orchestrator
      .run_automation(CommandId::generate(), id)
      .unwrap();

    assert_eq!(other, thread);

    let state = fixture
      .wait(|state| {
        [run, second].iter().all(|run| {
          matches!(state.runs()[run].state, RunState::Completed { .. })
        })
      })
      .await;

    assert_eq!(state.automations()[&id].runs, [run, second]);

    assert_eq!(
      state.runs()[&second].transcript.items(),
      [Item::Message { text: "bar".into() }],
    );

    assert!(state.automations()[&id].next.is_some());

    orchestrator.pause_automation(id, true).unwrap();

    let (_, third) = orchestrator
      .run_automation(CommandId::generate(), id)
      .unwrap();

    let state = fixture
      .wait(|state| {
        matches!(state.runs()[&third].state, RunState::Completed { .. })
      })
      .await;

    assert_eq!(state.automations()[&id].next, None);
  }

  #[tokio::test]
  async fn automation_errors() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let create = |spec: AutomationSpec| {
      orchestrator
        .create_automation(CommandId::generate(), spec, None)
        .unwrap_err()
        .to_string()
    };

    assert_eq!(
      create(spec(
        project,
        Schedule::Once {
          at: Timestamp::from(1),
        },
      )),
      "schedule has no run in the future",
    );

    assert_eq!(
      create(AutomationSpec {
        harness: "qux".parse().unwrap(),
        ..spec(project, every(1))
      }),
      "harness `qux` not found",
    );

    let missing = AutomationId::generate();

    assert_eq!(
      orchestrator
        .run_automation(CommandId::generate(), missing)
        .unwrap_err()
        .to_string(),
      format!("automation `{missing}` not found"),
    );

    assert_eq!(
      orchestrator
        .pause_automation(missing, false)
        .unwrap_err()
        .to_string(),
      format!("automation `{missing}` not found"),
    );

    assert_eq!(
      orchestrator
        .update_automation(missing, spec(project, every(1)),)
        .unwrap_err()
        .to_string(),
      format!("automation `{missing}` not found"),
    );
  }

  #[tokio::test]
  async fn automation_schedule() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let hourly = Schedule::Cron {
      expression: "0 * * * *".parse().unwrap(),
    };

    let id = orchestrator
      .create_automation(
        CommandId::generate(),
        spec(project, hourly.clone()),
        None,
      )
      .unwrap();

    let automation =
      || orchestrator.state().borrow().automations()[&id].clone();

    let due = automation().next.unwrap();

    let hour = Duration::from_hours(1);

    orchestrator.tick(due + Duration::from_mins(11));

    assert_eq!(
      automation(),
      Automation {
        next: Some(due + hour),
        paused: false,
        runs: Vec::new(),
        skipped: Some(Orchestrator::MISSED.into()),
        spec: spec(project, hourly.clone()),
        thread: None,
      },
    );

    orchestrator.tick(due + hour + Duration::from_mins(5));

    let fired = automation();

    assert_eq!(fired.next, Some(due + hour * 2));

    assert_eq!(fired.skipped, None);

    let [run] = fired.runs[..] else {
      panic!("expected one run, got {:?}", fired.runs);
    };

    assert_eq!(
      fired.thread,
      Some(orchestrator.state().borrow().runs()[&run].thread),
    );

    orchestrator
      .update_automation(
        id,
        AutomationSpec {
          title: "qux".into(),
          ..spec(project, hourly.clone())
        },
      )
      .unwrap();

    assert_eq!(automation().next, fired.next);

    orchestrator
      .update_automation(id, spec(project, every(1)))
      .unwrap();

    assert_ne!(automation().next, fired.next);

    orchestrator.pause_automation(id, true).unwrap();

    assert_eq!(
      orchestrator
        .pause_automation(id, true)
        .unwrap_err()
        .to_string(),
      format!("automation `{id}` is already paused"),
    );

    orchestrator.tick(due + hour * 24);

    assert_eq!(automation().runs, fired.runs);

    orchestrator
      .update_automation(id, spec(project, hourly))
      .unwrap();

    assert_eq!(automation().next, None);

    orchestrator.pause_automation(id, false).unwrap();

    assert!(automation().next.is_some());

    orchestrator.delete_automation(id).unwrap();

    assert!(orchestrator.state().borrow().automations().is_empty());

    fixture
      .wait(|state| state.runs().values().all(|run| !run.state.is_active()))
      .await;
  }

  #[tokio::test]
  async fn automation_thread() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let thread = orchestrator
      .create_thread(CommandId::generate(), project, "foo", None)
      .await
      .unwrap();

    let busy = orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "wait".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    fixture
      .wait(|state| state.runs()[&busy].state == RunState::Running)
      .await;

    assert_eq!(
      orchestrator
        .create_automation(
          CommandId::generate(),
          AutomationSpec {
            harness: "bar".parse().unwrap(),
            ..spec(project, every(1))
          },
          Some(thread),
        )
        .unwrap_err()
        .to_string(),
      format!("thread `{thread}` uses harness `foo`"),
    );

    let id = orchestrator
      .create_automation(
        CommandId::generate(),
        spec(project, every(1)),
        Some(thread),
      )
      .unwrap();

    let automation =
      || orchestrator.state().borrow().automations()[&id].clone();

    let due = automation().next.unwrap();

    orchestrator.tick(due);

    let [queued] = automation().runs[..] else {
      panic!("expected one run");
    };

    let later = automation().next.unwrap();

    orchestrator.tick(later);

    assert_eq!(
      automation(),
      Automation {
        next: Some(later + Duration::from_mins(1)),
        paused: false,
        runs: vec![queued],
        skipped: Some(Orchestrator::WAITING.into()),
        spec: spec(project, every(1)),
        thread: Some(thread),
      },
    );

    let state = orchestrator.state().borrow().clone();

    assert_eq!(state.runs()[&queued].thread, thread);

    assert_eq!(state.runs()[&queued].state, RunState::Queued);

    orchestrator.cancel(queued).await.unwrap();

    orchestrator.cancel(busy).await.unwrap();

    fixture
      .wait(|state| state.runs()[&busy].state != RunState::Running)
      .await;

    orchestrator.tick(later + Duration::from_mins(1));

    let [_, fired] = automation().runs[..] else {
      panic!("expected two runs");
    };

    fixture
      .wait(|state| {
        matches!(state.runs()[&fired].state, RunState::Completed { .. })
      })
      .await;
  }

  fn git(dir: &Utf8Path, args: &[&str]) -> String {
    let output = std::process::Command::new("git")
      .arg("-C")
      .arg(dir)
      .args(args)
      .output()
      .unwrap();

    assert!(output.status.success(), "{output:?}");

    String::from_utf8(output.stdout)
      .unwrap()
      .trim_end()
      .to_owned()
  }

  async fn open(fixture: &Fixture, title: &str) -> (ThreadId, Thread) {
    for (key, value) in [
      ("user.name", "foo"),
      ("user.email", "foo@bar"),
      ("commit.gpgsign", "false"),
    ] {
      git(&fixture.repository, &["config", key, value]);
    }

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator
      .open_project(&fixture.repository)
      .await
      .unwrap();

    let id = orchestrator
      .create_thread(CommandId::generate(), project, title, None)
      .await
      .unwrap();

    let thread = fixture
      .wait(|state| !state.threads()[&id].worktree_state.pending())
      .await
      .threads()[&id]
      .clone();

    (id, thread)
  }

  fn phases(fixture: &Fixture) -> Vec<CommitPhase> {
    fixture
      .orchestrator
      .subscribe(0)
      .unwrap()
      .records
      .into_iter()
      .filter_map(|record| match record.event {
        Event::WorktreeCommitPhase { phase, .. } => Some(phase),
        _ => None,
      })
      .collect()
  }

  async fn settled(
    fixture: &Fixture,
    id: ThreadId,
    command: Command,
  ) -> Thread {
    fixture.orchestrator.execute(None, command).await.unwrap();

    fixture
      .wait(|state| {
        !matches!(
          state.threads()[&id].commit,
          Some(CommitState::Committing { .. })
        )
      })
      .await
      .threads()[&id]
      .clone()
  }

  #[tokio::test]
  async fn commit_message() {
    let fixture = Fixture::default();

    let (id, thread) = open(&fixture, "bar").await;

    let commit = |path: &'static str, contents: &'static str| {
      std::fs::write(thread.worktree.join(path), contents).unwrap();

      settled(
        &fixture,
        id,
        Command::Commit {
          message: None,
          publish: Publish::Commit,
          thread: id,
        },
      )
    };

    commit("foo", "fail\n").await;

    assert_eq!(git(&thread.worktree, &["log", "-1", "--format=%B"]), "bar");

    commit("bar", "baz\n").await;

    assert_eq!(
      git(&thread.worktree, &["log", "-1", "--format=%B"]),
      "Foo bar\n\n- baz",
    );

    assert_eq!(
      phases(&fixture),
      [
        CommitPhase::Generating,
        CommitPhase::Committing,
        CommitPhase::Generating,
        CommitPhase::Committing,
      ],
    );
  }

  #[tokio::test]
  async fn network_timeout() {
    let fixture = Fixture::new(Timing {
      network: Duration::from_millis(100),
      ..Timing::default()
    });

    fixture.orchestrator.use_gh(
      Utf8Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fake-gh.sh"),
    );

    let repository = &fixture.repository;

    git(
      repository,
      &["remote", "add", "origin", "https://github.com/foo/bar"],
    );

    for (key, value) in [
      ("remote.origin.pushurl", "ssh://foo/bar"),
      ("ssh.variant", "simple"),
      (
        "core.sshCommand",
        "while kill -0 $PPID 2>/dev/null; do sleep 0.1; done; :",
      ),
    ] {
      git(repository, &["config", key, value]);
    }

    std::fs::write(repository.join(".git/gh-hang"), "").unwrap();

    let (id, thread) = open(&fixture, "foo").await;

    std::fs::write(thread.worktree.join("foo"), "bar\n").unwrap();

    for (command, expected) in [
      (
        Command::Commit {
          message: None,
          publish: Publish::PullRequest,
          thread: id,
        },
        "`gh auth status` did not finish within 100ms",
      ),
      (
        Command::Commit {
          message: Some("foo".into()),
          publish: Publish::Push,
          thread: id,
        },
        "`git push` did not finish within 100ms",
      ),
    ] {
      assert_eq!(
        settled(&fixture, id, command).await.commit,
        Some(CommitState::Failed {
          message: expected.into(),
        }),
      );
    }
  }

  #[tokio::test]
  async fn pull_request() {
    let fixture = Fixture::default();

    fixture.orchestrator.use_gh(
      Utf8Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fake-gh.sh"),
    );

    let (local, _) = open(&fixture, "foo").await;

    let open_pull_request = |thread| Command::Commit {
      message: None,
      publish: Publish::PullRequest,
      thread,
    };

    assert_eq!(
      fixture
        .orchestrator
        .execute(None, open_pull_request(local))
        .await
        .unwrap_err()
        .to_string(),
      r#"Add an "origin" remote before creating a pull request."#,
    );

    let repository = &fixture.repository;

    let remote = repository.with_file_name("remote");

    git(
      repository.parent().unwrap(),
      &["init", "-q", "--bare", "remote"],
    );

    git(
      repository,
      &["remote", "add", "origin", "https://github.com/foo/bar.git"],
    );

    git(
      repository,
      &["config", "remote.origin.pushurl", remote.as_str()],
    );

    let (id, thread) = open(&fixture, "bar").await;

    std::fs::write(thread.worktree.join("foo"), "bar\n").unwrap();

    fixture
      .orchestrator
      .execute(
        None,
        Command::Send {
          attachments: Vec::new(),
          harness: Some("foo".parse().unwrap()),
          interrupt: false,
          text: "baz".parse().unwrap(),
          thread: id,
        },
      )
      .await
      .unwrap();

    let pull_request = PullRequest {
      number: 1,
      title: "Foo bar".into(),
      url: "https://github.com/foo/bar/pull/1".into(),
    };

    for _ in 0..2 {
      let thread = settled(&fixture, id, open_pull_request(id)).await;

      assert_eq!(thread.pull_request, Some(pull_request.clone()));

      assert_eq!(
        thread.commit,
        Some(CommitState::Committed {
          commit: git(&thread.worktree, &["rev-parse", "HEAD"]),
          pushed: true,
        }),
      );
    }

    assert_eq!(
      git(
        &remote,
        &["log", "-1", "--format=%s", &format!("mikage/{id}")]
      ),
      "Foo bar",
    );

    assert_eq!(
      std::fs::read_to_string(repository.join(".git/gh.log")).unwrap(),
      indoc::indoc! {"
        auth status --hostname github.com
        pr view --json number,state,title,url
        repo view --json defaultBranchRef --jq .defaultBranchRef.name
        pr create --title Foo bar --body ## Summary
        - USER: baz
        -  1 file changed, 1 insertion(+)
        - +bar
        pr view --json number,state,title,url
        auth status --hostname github.com
        pr view --json number,state,title,url
      "},
    );

    assert_eq!(
      phases(&fixture),
      [
        CommitPhase::Generating,
        CommitPhase::Committing,
        CommitPhase::Pushing,
        CommitPhase::Describing,
        CommitPhase::Opening,
        CommitPhase::Pushing,
      ],
    );

    let offline = repository.join(".git/gh-offline");

    std::fs::write(&offline, "").unwrap();

    assert_eq!(
      settled(&fixture, id, open_pull_request(id)).await.commit,
      Some(CommitState::Failed {
        message: "`gh pr view --json number,state,title,url` failed: error \
                  connecting to api.github.com"
          .into(),
      }),
    );

    std::fs::remove_file(offline).unwrap();

    for (url, gh, expected) in [
      (
        "https://github.example.com/foo/bar",
        "../../tests/fake-gh.sh",
        "GitHub is not authenticated on this server. Sign in or configure \
         credentials using the `gh` tool on the server host to enable \
         change request features.",
      ),
      (
        "https://gitlab.com/foo/bar",
        "../../tests/fake-gh.sh",
        "Remote `origin` (`https://gitlab.com/foo/bar`) is not on GitHub. \
         No pull request was opened.",
      ),
      (
        "https://github.com/foo/bar",
        "missing",
        "GitHub is not available on this server: Install the GitHub \
         command-line tool (`gh`) via https://cli.github.com/ or your \
         package manager (for example `brew install gh`).",
      ),
    ] {
      git(repository, &["remote", "set-url", "origin", url]);

      fixture
        .orchestrator
        .use_gh(Utf8Path::new(env!("CARGO_MANIFEST_DIR")).join(gh));

      assert_eq!(
        settled(&fixture, id, open_pull_request(id)).await.commit,
        Some(CommitState::Failed {
          message: expected.into(),
        }),
      );
    }
  }

  fn completed(project: ProjectId, run: RunId, items: &str) -> Vec<Event> {
    let (thread, session) = (ThreadId::generate(), SessionId::generate());

    vec![
      Event::ProjectCreated {
        id: project,
        name: "foo".into(),
        root: "/foo".into(),
      },
      Event::ThreadCreated {
        id: thread,
        parent: None,
        pending: false,
        project,
        title: "foo".into(),
        worktree: "/bar".into(),
      },
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: "foo".parse().unwrap(),
        id: session,
        native: None,
        thread,
      },
      Event::RunStarted {
        id: run,
        prompt: "foo".into(),
        session,
      },
      Event::RunCompleted {
        id: run,
        stop_reason: StopReason::EndTurn,
        transcript: items
          .chars()
          .map(|c| match c {
            'm' => Item::Message { text: "foo".into() },
            _ => Item::ToolCall {
              detail: ToolDetail::default(),
              id: "foo".into(),
              status: ToolCallStatus::Completed,
              title: "foo".into(),
            },
          })
          .collect::<Vec<Item>>()
          .into(),
      },
    ]
  }

  #[tokio::test]
  async fn flush_keeps_items() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let run = RunId::generate();

    let mut events = completed(ProjectId::generate(), run, "");

    events.pop();

    let started = events.pop().unwrap();

    let Event::RunStarted { session, .. } = started else {
      panic!("expected a started run");
    };

    for event in events {
      orchestrator.append(event).unwrap();
    }

    let transcript =
      Transcript::from(vec![Item::Message { text: "foo".into() }]);

    orchestrator.0.streams.push(
      run,
      session,
      AgentEvent::MessageChunk { text: "foo".into() },
    );

    orchestrator.flush(run);

    orchestrator.append(started).unwrap();

    orchestrator.flush(run);

    assert_eq!(
      orchestrator.state().borrow().runs()[&run].transcript,
      transcript,
    );
  }

  #[tokio::test]
  async fn queue_summaries() {
    let dir = TempDir::new().unwrap();

    let data = Utf8Path::from_path(dir.path()).unwrap();

    let run = RunId::generate();

    Store::open(&data.join("mikage.redb"))
      .unwrap()
      .commit(
        Timestamp::from(1),
        Commit {
          events: completed(ProjectId::generate(), run, "cccm"),
          ..Commit::default()
        },
        &State::default(),
      )
      .unwrap();

    let orchestrator = Orchestrator::open(
      data,
      Acp,
      vec![Fixture::harness("foo", &[])],
      Timing::default(),
    )
    .unwrap();

    orchestrator.queue_summaries(run);

    let state = tokio::time::timeout(
      Duration::from_secs(5),
      orchestrator
        .state()
        .wait_for(|state| !state.runs()[&run].summaries.is_empty()),
    )
    .await
    .unwrap()
    .unwrap()
    .clone();

    assert_eq!(state.runs()[&run].summaries, [(0, "Foo 1".into())].into());
  }

  #[tokio::test]
  async fn summarize() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        orchestrator
          .open_project(&fixture.repository)
          .await
          .unwrap(),
        "foo",
        None,
      )
      .await
      .unwrap();

    let run = orchestrator
      .send(
        CommandId::generate(),
        thread,
        "foo".parse().unwrap(),
        "steps".into(),
        Vec::new(),
        false,
      )
      .await
      .unwrap();

    let state = fixture
      .wait(|state| !state.runs()[&run].summaries.is_empty())
      .await;

    assert_eq!(state.runs()[&run].summaries, [(0, "Foo 1".into())].into());
  }

  #[test]
  fn summarizable() {
    #[track_caller]
    fn case(
      items: &str,
      summarized: Option<usize>,
      enabled: bool,
      expected: &[(usize, usize)],
    ) {
      let (project, run) = (ProjectId::generate(), RunId::generate());

      let mut events = completed(project, run, items);

      events.push(Event::SettingChanged {
        key: SettingKey::Summaries,
        scope: Scope::Project(project),
        value: Some(SettingValue::Bool(enabled)),
      });

      events.extend(summarized.map(|first| Event::StepsSummarized {
        first,
        run,
        summary: "foo".into(),
      }));

      let mut state = State::default();

      for event in &events {
        state.apply(event).unwrap();
      }

      assert_eq!(
        Orchestrator::summarizable(&state, run)
          .into_iter()
          .map(|group| (group.start, group.end))
          .collect::<Vec<(usize, usize)>>(),
        expected,
      );
    }

    case("cccmcc", None, true, &[(0, 3)]);
    case("cccmccc", None, true, &[(0, 3), (4, 7)]);
    case("cccmccc", Some(0), true, &[(4, 7)]);
    case("ccc", None, false, &[]);
  }
}
