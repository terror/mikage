use super::*;

#[derive(Clone)]
pub struct Orchestrator(Arc<Inner>);

struct Inner {
  data: Utf8PathBuf,
  failed: watch::Sender<Option<Failure>>,
  gh: Mutex<Gh>,
  harnesses: Arc<Harnesses>,
  log: Arc<Log>,
  monitor: Monitor,
  rewinding: Mutex<HashMap<CommandId, oneshot::Sender<Result<(), String>>>>,
  sessions: Sessions,
  streams: Streams,
  summaries: Summaries,
  timing: Timing,
  tools: OnceLock<Option<Arc<dyn ToolServer>>>,
  transports: OnceLock<&'static [Transport]>,
  waiting: Mutex<Vec<Waiter>>,
  worktrees: Worktrees,
}

impl Orchestrator {
  const ANSWER: usize = 8000;

  const DATABASE: &str = "mikage.redb";

  const HEAD: &str = "HEAD";

  pub(crate) const LOGS: &str = "logs";

  const MAX_CHILDREN: usize = 4;

  const MAX_DEPTH: usize = 2;

  const MISSED: &str =
    "missed a scheduled run because the server was not running at that time";

  const SCRATCH: &str = "scratch";

  const SERVE_LOG: &str = "serve.log";

  const SERVE_LOG_LIMIT: u64 = 10 << 20;

  const SUGGESTION_TIMEOUT: Duration = Duration::from_secs(30);

  const SUMMARY_CALLS: usize = 3;

  const SUMMARY_TIMEOUT: Duration = Duration::from_secs(30);

  const TICK: Duration = Duration::from_mins(1);

  const TITLE_TIMEOUT: Duration = Duration::from_secs(30);

  const WAITING: &str = "the previous run is still queued";

  pub fn acknowledge(&self, id: TaskId) -> Result {
    self.log().commit(|state| {
      let task = state.task(id)?;

      if matches!(task.delivery(), Some(Delivery::Acknowledged) | None) {
        return Ok(Commit::new());
      }

      let wake = task.wake().filter(|run| {
        state
          .runs()
          .get(run)
          .is_some_and(|run| run.state == RunState::Queued)
      });

      Ok(
        Commit::new()
          .event(Event::TaskAcknowledged { id })
          .events(wake.map(|id| Event::RunCancelled { id })),
      )
    })
  }

  fn active(&self, thread: ThreadId) -> Option<RunId> {
    self.log().read().running(thread).map(|(id, _)| id)
  }

  fn adding(
    state: &State,
    command: CommandId,
    thread: ThreadId,
  ) -> Result<Enqueue> {
    let add = Effect::AddWorktree {
      request: state.thread(thread)?.request.clone(),
      thread,
    };

    Ok(add.enqueue(command))
  }

  fn admit(
    &self,
    state: &State,
    spec: &AutomationSpec,
    thread: Option<ThreadId>,
  ) -> Result {
    self.0.harnesses.get(state.settings(), &spec.harness)?;

    if let Some(thread) = thread {
      Self::lock(state, thread, &spec.harness)?;
    }

    Ok(())
  }

  fn adopt(
    &self,
    state: &State,
    command: CommandId,
    id: AutomationId,
    spec: &AutomationSpec,
  ) -> (ThreadId, Commit) {
    let (thread, mut commit) = self.thread_created(
      state,
      command,
      spec.project,
      &spec.title,
      None,
      None,
    );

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

  #[cfg(test)]
  fn allow_local_clones(&self) {
    self.0.transports.set(&[Transport::File]).ok();
  }

  fn answer(run: &Run) -> Option<&str> {
    run
      .transcript
      .items()
      .iter()
      .rev()
      .find_map(|item| match item {
        Item::Message { text } => Some(text.as_str()),
        Item::Compaction { .. }
        | Item::Plan { .. }
        | Item::Retry(_)
        | Item::Thought { .. }
        | Item::ToolCall { .. } => None,
      })
  }

  fn archive_thread(&self, id: ThreadId, archived: bool) -> Result {
    self.log().append(if archived {
      Event::ThreadArchived { id }
    } else {
      Event::ThreadUnarchived { id }
    })
  }

  pub async fn cancel(&self, id: RunId) -> Result {
    let run = self.log().decide(|state| {
      let run = state.run(id)?.clone();

      let commit = match run.state {
        RunState::Cancelled
        | RunState::Completed { .. }
        | RunState::Failed { .. }
        | RunState::Limited { .. } => {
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

  fn cancel_clone(&self, id: CloneId) -> Result {
    self.log().append(Event::CloneCancelled { id })
  }

  fn cancel_queue(state: &State, thread: ThreadId) -> Vec<Event> {
    state
      .queue(thread)
      .into_iter()
      .map(|(run, _)| Event::RunCancelled { id: run })
      .collect()
  }

  fn cancel_queued(&self, thread: ThreadId) -> Result {
    self.log().commit(|state| {
      Ok(Commit::new().events(Self::cancel_queue(state, thread)))
    })
  }

  pub async fn cancel_task(&self, id: TaskId) -> Result {
    let tasks = {
      let state = self.log().read();

      state.task(id)?;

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
        .filter(|task| state.tasks()[task].state == TaskState::Running)
        .map(|task| (task, state.tasks()[&task].child))
        .collect::<Vec<(TaskId, ThreadId)>>()
    };

    for (task, child) in tasks {
      self.log().record(&Event::TaskEnded {
        id: task,
        state: TaskOutcome::Cancelled,
        wake: None,
      });

      let runs = self
        .log()
        .read()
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

  async fn clone_project(
    &self,
    command: CommandId,
    root: &Utf8Path,
    url: CloneUrl,
  ) -> Result<CloneId> {
    ensure! {
      url
        .transport()
        .is_some_and(|transport| self.transports().contains(&transport)),
      error::CloneTransport { url },
    }

    let root = Self::expand(root)?;

    Self::vacant(&root).await?;

    let id = CloneId::generate();

    self.log().commit(|_| {
      Ok(
        Commit::new()
          .event(Event::CloneStarted { id, root, url })
          .effect(Effect::Clone { clone: id }.enqueue(command)),
      )
    })?;

    Ok(id)
  }

  async fn clone_repository(&self, id: CloneId) -> Result<Vec<Event>> {
    let cloning = |state: &State| {
      state.clones().get(&id).is_some_and(ProjectClone::cloning)
    };

    let Some(clone) = self.log().read().clones().get(&id).cloned() else {
      return Ok(Vec::new());
    };

    if !clone.cloning() {
      return Ok(Vec::new());
    }

    let outcome = CloneJob {
      root: &clone.root,
      transports: self.transports(),
      url: &clone.url,
    }
    .run(
      self.log().until(|state| !cloning(state)),
      |stage, percent| {
        if cloning(&self.log().read()) {
          self
            .log()
            .record(&Event::CloneProgressed { id, percent, stage });
        }
      },
    )
    .await?;

    match outcome {
      CloneOutcome::Cancelled => Ok(Vec::new()),
      CloneOutcome::Cloned => Ok(vec![Event::CloneFinished {
        id,
        project: self.open_project(&clone.root).await?,
      }]),
      CloneOutcome::Failed { message } => {
        Ok(vec![Event::CloneFailed { id, message }])
      }
    }
  }

  pub(crate) async fn close_thread(
    &self,
    command: CommandId,
    id: ThreadId,
  ) -> Result {
    let thread = self.log().thread(id)?;

    self.cancel_queued(id)?;

    if let Some(run) = self.active(id) {
      self.cancel(run).await.ok();

      tokio::time::timeout(
        self.0.timing.stop,
        self.log().until(|state| {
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
        |state, _| {
          let kept = state.in_checkout(id)
            || Worktrees::shared(state, id, &thread.worktree);

          let remove = (!kept)
            .then(|| Effect::RemoveWorktree { thread: id }.enqueue(command));

          Commit::new()
            .effects(remove)
            .event(Event::ThreadClosed { id })
        },
      )
      .await
  }

  pub fn close_thread_after_turn(
    &self,
    command: CommandId,
    id: ThreadId,
  ) -> Result {
    self.log().commit(|state| {
      state.thread(id)?;

      let close = Effect::CloseThread { thread: id };

      Ok(Commit::new().effect(close.enqueue(command)))
    })
  }

  pub(crate) fn commit_changes(
    &self,
    command: CommandId,
    thread: ThreadId,
    branch: Option<&str>,
    files: Option<&[String]>,
    message: Option<&str>,
    publish: Publish,
  ) -> Result {
    let message = message
      .map(str::trim)
      .filter(|message| !message.is_empty())
      .map(str::to_owned);

    ensure! {
      files.is_none_or(|files| !files.is_empty()),
      error::NoFilesChosen,
    }

    self.log().commit(|state| {
      let current = state.thread(thread)?;

      ensure! {
        publish != Publish::PullRequest || current.remote.is_some(),
        error::PullRequestNoRemote { id: thread },
      }

      ensure! {
        publish != Publish::PullRequest || current.branch.is_some(),
        error::PullRequestDetached { id: thread },
      }

      ensure! {
        publish == Publish::Commit || current.remote.is_some(),
        error::NoRemote { id: thread },
      }

      let effect = Effect::Commit {
        branch: branch.map(str::to_owned),
        files: files.map(<[String]>::to_vec),
        message: message.clone(),
        publish,
        thread,
      };

      Ok(
        Commit::new()
          .effect(effect.enqueue(command))
          .event(Event::WorktreeCommitting {
            message,
            publish,
            thread,
          })
          .receipt(command, &Response::Done),
      )
    })
  }

  async fn commit_message(
    &self,
    id: ThreadId,
    thread: &Thread,
    lease: &Lease,
    files: Option<&[String]>,
  ) -> Result<String> {
    self.phase(id, CommitPhase::Generating)?;

    let (files, patch) = Repository::staged(lease, files).await?;

    let prompt = CommitPrompt {
      branch: thread.branch.as_deref(),
      files: &files,
      patch: patch.as_deref(),
      subject_len: Reply::SUBJECT_LEN,
    }
    .render();

    let message = match self.0.harnesses.write(thread, prompt).await {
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
    agreed: Option<&str>,
    files: Option<&[String]>,
    message: Option<&str>,
    publish: Publish,
  ) -> Result<Vec<Event>> {
    let lease = self.0.worktrees.lease(id).await?;

    let worktree = &thread.worktree;

    let checkout = self.log().read().in_checkout(id);

    let branch = Self::landing(worktree, checkout, agreed, publish).await?;

    let thread = &Thread {
      branch: branch.clone(),
      ..thread.clone()
    };

    let landing = branch.as_deref().filter(|_| checkout);

    let repository = Repository::open(worktree).await?;

    let remote = match landing {
      Some(branch) => repository.remote_of(branch).await?,
      None => repository.remote().await?,
    };

    let gh = self.0.gh.lock().unwrap().clone();

    let github = GitHub {
      gh: &gh,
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
        CommitPhase::Generating
        | CommitPhase::Pulling
        | CommitPhase::Queued => false,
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
        None => self.commit_message(id, thread, &lease, files).await?,
      };

      if let Some(branch) = &branch {
        Self::landing(worktree, checkout, Some(branch), publish).await?;
      }

      self.phase(id, CommitPhase::Committing)?;

      Repository::commit(&lease, &message, files).await?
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

      Repository::push(worktree, &remote, landing, self.0.timing.network)
        .await?;

      if publish == Publish::PullRequest {
        self
          .pull_request(id, thread, landing.and(Some(&remote)), &github)
          .await
          .map(Some)
      } else {
        self.sync_pull_request(id).await;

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
    self.log().append(Event::ThreadConfigured {
      id: thread,
      option: option.clone(),
      value,
    })?;

    let Some(id) = self.live(thread) else {
      return Ok(());
    };

    let (_guard, session) = self.configuring(id).await?;

    let Some(value) = self.log().thread(thread)?.config.remove(&option) else {
      return Ok(());
    };

    let options = session.configure(option, value).await?;

    self
      .log()
      .append(Event::SessionConfigured { id, options })?;

    Ok(())
  }

  async fn configuring(
    &self,
    id: SessionId,
  ) -> Result<(OwnedMutexGuard<()>, Arc<dyn Session>)> {
    self
      .0
      .sessions
      .configure(id)
      .await
      .context(error::SessionNotLive { id })
  }

  fn continued(
    state: &State,
    command: CommandId,
    thread: ThreadId,
  ) -> Result<Commit> {
    let current = state.thread(thread)?;

    let harness = current
      .harness
      .clone()
      .context(error::NotLimited { id: thread })?;

    let reopened = Self::reopened(state, command, thread)?;

    let resumed = if current.paused() {
      Self::resumed(state, command, thread)?
    } else {
      Commit::new()
    };

    let (_, queued) = Self::queued(
      command,
      thread,
      harness,
      Prompt {
        attachments: Vec::new(),
        mode: SendMode::Steer,
        origin: Origin::User,
        text: Continuation.render(),
      },
    );

    Ok(reopened.and(resumed).and(queued))
  }

  fn create_automation(
    &self,
    command: CommandId,
    spec: AutomationSpec,
    thread: Option<ThreadId>,
  ) -> Result<AutomationId> {
    self.log().decide(|state| {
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
    })
  }

  async fn create_project(&self, root: &Utf8Path) -> Result<ProjectId> {
    let root = Self::expand(root)?;

    Self::vacant(&root).await?;

    Repository::init(&root).await?;

    self.open_project(&root).await
  }

  pub async fn create_thread(
    &self,
    command: CommandId,
    project: ProjectId,
    title: &str,
    placement: Placement,
  ) -> Result<ThreadId> {
    let root = self.log().project(project)?.root;

    let (base, checkout) = match placement {
      Placement::Checkout => {
        ensure! {
          self.log().read().scratch() != Some(project),
          error::CheckoutScratch,
        }

        Repository::open(&root).await?;

        ensure! {
          Repository::head(&root).await.is_ok(),
          error::RepositoryEmpty { path: root },
        }

        (None, Some(root))
      }
      Placement::Worktree { base: Some(base) } => {
        let commit = Repository::open(&root).await?.resolve(&base).await?;

        (Some((base, commit)), None)
      }
      Placement::Worktree { base: None } => (None, None),
    };

    self.log().decide(|state| {
      let (id, commit) =
        self.thread_created(state, command, project, title, base, checkout);

      Ok((
        id,
        commit.receipt(command, &Response::ThreadCreated { thread: id }),
      ))
    })
  }

  async fn decline(&self, session: SessionId) {
    let approvals = self
      .log()
      .read()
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
    self.log().commit(|state| {
      let current = state.thread(thread)?;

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

      Ok(Commit::new().events(events))
    })
  }

  fn delegate(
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

    self.log().decide(|state| {
      self.0.harnesses.get(state.settings(), &harness)?;

      let current = state.thread(parent)?;

      let running = state
        .tasks()
        .values()
        .filter(|task| {
          task.parent == parent && task.state == TaskState::Running
        })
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

      let add = isolated
        .then(|| Self::requested(command, thread, WorktreeRequest::default()));

      let (run, queued) = Self::queued(
        command,
        thread,
        harness,
        Prompt {
          attachments: Vec::new(),
          mode: SendMode::Queue,
          origin: Origin::Task { task },
          text: prompt,
        },
      );

      let response = Response::Delegated { run, task, thread };

      let commit = Commit::new()
        .event(Event::ThreadCreated {
          id: thread,
          parent: Some(parent),
          pending: isolated,
          project: current.project,
          title: title.clone(),
          worktree,
        })
        .and(add.unwrap_or_default())
        .events(mode.map(|option| Event::ThreadConfigured {
          id: thread,
          option: option.id.clone(),
          value: option.current.clone(),
        }))
        .and(queued)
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

  fn delete_automation(&self, id: AutomationId) -> Result {
    self.log().append(Event::AutomationDeleted { id })
  }

  async fn delete_thread(&self, command: CommandId, id: ThreadId) -> Result {
    let thread = self.log().thread(id)?;

    ensure! {
      self.active(id).is_none(),
      error::ThreadRunning { id },
    }

    let root = self.log().project(thread.project)?.root;

    self
      .end_threads(
        |_| vec![id],
        |_, _| {
          let delete = Effect::DeleteWorktree {
            root: root.clone(),
            thread: id,
            worktree: thread.worktree.clone(),
          };

          Commit::new()
            .effect(delete.enqueue(command))
            .event(Event::ThreadDeleted { id })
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
    let steer = prompt.mode == SendMode::Steer;

    let active = steer.then(|| self.active(thread)).flatten();

    let declining = prompt.origin.is_user() && !steer;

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
      Command::CancelClone { clone } => {
        self.cancel_clone(clone)?;
        Ok(Response::Done)
      }
      Command::CancelWorktree { thread } => {
        self.log().append(Event::WorktreeCancelled { thread })?;
        Ok(Response::Done)
      }
      Command::Cleanup => Ok(Response::CleanupStarted {
        cleanup: self.0.worktrees.clean(command).await?,
      }),
      Command::CloneProject { root, url } => Ok(Response::CloneStarted {
        clone: self.clone_project(command, &root, url).await?,
      }),
      Command::CloseThread { thread } => {
        self.close_thread(command, thread).await?;
        Ok(Response::Done)
      }
      Command::Commit {
        branch,
        files,
        message,
        publish,
        thread,
      } => {
        self.commit_changes(
          command,
          thread,
          branch.as_deref(),
          files.as_deref(),
          message.as_deref(),
          publish,
        )?;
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
      Command::Branches {
        thread: Some(thread),
        ..
      } => {
        let worktree = self.log().thread(thread)?.worktree;

        let (branches, occupied) = Repository::heads(&worktree).await?;

        Ok(Response::Branches {
          branches,
          current: Repository::branch(&worktree).await?,
          default: Repository::open(&worktree).await?.trunk().await?,
          occupied,
        })
      }
      Command::Branches {
        project,
        thread: None,
      } => {
        let repository =
          Repository::open(&self.log().project(project)?.root).await?;

        let (branches, current) = repository.branches().await?;

        let named = self
          .log()
          .read()
          .threads()
          .values()
          .filter_map(|thread| thread.named.clone())
          .collect::<BTreeSet<String>>();

        Ok(Response::Branches {
          branches: branches
            .into_iter()
            .filter(|branch| !named.contains(branch))
            .collect(),
          current,
          default: repository.trunk().await?,
          occupied: Vec::new(),
        })
      }
      Command::ConfigureSettings { changes } => {
        self.0.harnesses.configure(changes)?;
        Ok(Response::Done)
      }
      Command::CreateAutomation { spec, thread } => {
        Ok(Response::AutomationCreated {
          automation: self.create_automation(command, spec, thread)?,
        })
      }
      Command::CreateBranch { branch, thread } => {
        self.switch_branch(thread, &branch, true).await?;
        Ok(Response::Done)
      }
      Command::CreateProject { root } => Ok(Response::ProjectOpened {
        project: self.create_project(&root).await?,
      }),
      Command::CreateThread {
        placement,
        project,
        title,
      } => Ok(Response::ThreadCreated {
        thread: self
          .create_thread(command, project, &title, placement)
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
        files: self.0.worktrees.diff(thread, &options).await?,
      }),
      Command::EditRun {
        attachments,
        run,
        text,
      } => {
        self.edit_run(run, text.to_string(), attachments)?;
        Ok(Response::Done)
      }
      Command::EndSession { session } => {
        self.end_session(session).await?;
        Ok(Response::Done)
      }
      Command::Files { project, thread } => {
        let root = match thread {
          Some(thread) => self.log().thread(thread)?.worktree,
          None => self.log().project(project)?.root,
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
      Command::MarkUnread { thread } => {
        self.mark_unread(thread)?;
        Ok(Response::Done)
      }
      Command::Message {
        from,
        interrupt,
        text,
        thread,
      } => Ok(Response::RunQueued {
        run: self.message(command, from, thread, text, interrupt).await?,
      }),
      Command::MoveRun { before, run } => {
        self.move_run(run, before)?;
        Ok(Response::Done)
      }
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
        self.0.harnesses.reprobe(harness.as_ref())?;
        Ok(Response::Done)
      }
      Command::Pull { thread } => {
        self.sync_changes(command, thread, None, SyncKind::Pull)?;
        Ok(Response::Done)
      }
      Command::Push { branch, thread } => {
        self.sync_changes(command, thread, branch, SyncKind::Push)?;
        Ok(Response::Done)
      }
      Command::ReadFile { path, thread } => {
        let worktree = self.log().thread(thread)?.worktree;

        let (contents, size) =
          path.parse::<WorktreePath>()?.read(worktree).await?;

        Ok(Response::File { contents, size })
      }
      Command::Refresh { thread } => {
        self.0.worktrees.refresh(thread).await?;
        self.sync_pull_request(thread).await;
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
      Command::ResumeLimited { thread, when } => {
        self.resume_limited(command, thread, when)?;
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
        mode,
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
            mode,
          )
          .await?,
      }),
      Command::ViewThread { run, thread } => {
        self.view_thread(run, thread)?;
        Ok(Response::Done)
      }
      Command::SignIn { harness, method } => {
        self.0.harnesses.sign_in(&harness, &method)?;
        Ok(Response::Done)
      }
      Command::SnoozeThread { thread, until } => {
        self.snooze_thread(thread, until)?;
        Ok(Response::Done)
      }
      Command::StartSideChat {
        attachments,
        text,
        thread,
      } => Ok(Response::ThreadCreated {
        thread: self.start_side_chat(
          command,
          thread,
          text.to_string(),
          attachments,
        )?,
      }),
      Command::SteerRun { run } => {
        self.steer_run(command, run).await?;
        Ok(Response::Done)
      }
      Command::Stop { run } => {
        self.stop(run).await?;
        Ok(Response::Done)
      }
      Command::SwitchBranch { branch, thread } => {
        self.switch_branch(thread, &branch, false).await?;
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
      .filter(|automation| automation.next() == Some(due))
  }

  fn edit_run(
    &self,
    id: RunId,
    text: String,
    attachments: Vec<Attachment>,
  ) -> Result {
    Self::sendable(&text, &attachments)?;

    self.log().commit(|state| {
      Self::unsteered(state, id)?;

      Ok(Commit::new().event(Event::RunEdited {
        attachments,
        id,
        prompt: text,
      }))
    })
  }

  async fn effect(&self, effect: &Effect) -> Result<Vec<Event>> {
    if let Effect::Clone { clone } = effect {
      return self.clone_repository(*clone).await;
    }

    let Some(id) = effect.thread() else {
      return Ok(Vec::new());
    };

    if let Effect::CleanWorktree { cleanup, path, .. } = effect {
      return self.0.worktrees.clean_one(*cleanup, id, path).await;
    }

    if let Effect::DeleteWorktree { root, worktree, .. } = effect {
      let repository = Repository::open(root).await?;

      self.0.worktrees.remove(&repository, id, worktree).await?;

      Worktrees::forget(&repository, id).await?;

      return Ok(Vec::new());
    }

    let Ok(thread) = self.log().thread(id) else {
      return Ok(Vec::new());
    };

    match effect {
      Effect::AddWorktree { request, .. } => {
        self.0.worktrees.prepare(id, &thread, request).await
      }
      Effect::CleanWorktree { .. }
      | Effect::Clone { .. }
      | Effect::DeleteWorktree { .. } => Ok(Vec::new()),
      Effect::CloseThread { .. } => {
        self.idle(id).await;

        if self.log().thread(id).is_ok_and(|thread| thread.is_open()) {
          self.close_thread(CommandId::generate(), id).await?;
        }

        Ok(Vec::new())
      }
      Effect::Commit {
        branch,
        files,
        message,
        publish,
        ..
      } => {
        let events = self
          .commit_worktree(
            id,
            &thread,
            branch.as_deref(),
            files.as_deref(),
            message.as_deref(),
            *publish,
          )
          .await?;

        let left = self
          .0
          .worktrees
          .refresh(id)
          .await?
          .filter(|(_, _, snapshot)| snapshot.dirty)
          .map(|(worktree, ..)| worktree);

        let committed = events
          .iter()
          .any(|event| matches!(event, Event::WorktreeCommitted { .. }));

        let left = left.filter(|_| committed).map(|worktree| {
          self
            .log()
            .read()
            .threads()
            .iter()
            .filter(|(_, thread)| {
              thread.worktree == worktree && thread.is_open()
            })
            .map(|(id, thread)| Event::WorktreeChanged {
              files: thread.changes.clone(),
              thread: *id,
              uncommitted: true,
            })
            .collect::<Vec<Event>>()
        });

        Ok(
          events
            .into_iter()
            .chain(left.into_iter().flatten())
            .collect(),
        )
      }
      Effect::Sync { branch, sync, .. } => {
        self
          .sync_worktree(id, &thread.worktree, branch.as_deref(), *sync)
          .await
      }
      Effect::RemoveWorktree { .. } => {
        let repository =
          Repository::open(&self.log().project(thread.project)?.root).await?;

        self
          .0
          .worktrees
          .remove(&repository, id, &thread.worktree)
          .await?;

        Ok(Vec::new())
      }
      Effect::Rewind { checkpoint, .. } => {
        for session in self.running_sessions(id) {
          self.end(session).await;
        }

        if let Some(checkpoint) = checkpoint {
          self.0.worktrees.ensure(id).await?;

          self.0.worktrees.restore(id, checkpoint).await?;

          self.0.worktrees.refresh(id).await?;
        }

        Ok(Vec::new())
      }
      Effect::StartTurn { harness, .. } => {
        Ok(self.start_turn(id, harness).await)
      }
      Effect::Suggest { run, .. } => self.suggest(*run).await,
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
      .log()
      .until(|state| {
        state
          .sessions()
          .get(&id)
          .is_none_or(|session| session.state == SessionState::Ended)
      })
      .await;
  }

  pub(crate) async fn end_session(&self, id: SessionId) -> Result {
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

      self.log().commit(|state| {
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

        Ok(Commit::new().events(queued).and(commit))
      })?;

      if running.is_empty() {
        return Ok(());
      }

      for session in running {
        self.end(session).await;
      }
    }
  }

  async fn end_turn(&self, run: RunId) {
    self.expire(run);

    self.flush(run);

    self.0.streams.finish(run);

    if let Err(error) = self.0.worktrees.checkpoint_end(run).await {
      eprintln!(
        "error: failed to checkpoint the end of run `{run}`: {}",
        ErrorChain(&error)
      );
    }
  }

  pub async fn execute(
    &self,
    request: Option<CommandId>,
    command: Command,
  ) -> Result<Response> {
    let Some(request) = request else {
      return self.dispatch(CommandId::generate(), command).await;
    };

    if let Some(response) = self.log().receipt(request)? {
      return Ok(response);
    }

    let result = self.dispatch(request, command).await;

    if matches!(
      result,
      Err(Error::Storage {
        source: mikage_storage::Error::Duplicate { .. },
        ..
      })
    ) && let Some(response) = self.log().receipt(request)?
    {
      return Ok(response);
    }

    debug_assert!(result.is_err() || self.log().receipt(request)?.is_some());

    result
  }

  fn expand(path: &Utf8Path) -> Result<Utf8PathBuf> {
    let path = match path.strip_prefix("~") {
      Ok(rest) => std::env::home_dir()
        .and_then(|home| Utf8PathBuf::try_from(home).ok())
        .context(error::HomeMissing)?
        .join(rest),
      Err(_) => path.to_owned(),
    };

    ensure! {
      path.is_absolute(),
      error::PathRelative { path },
    }

    Ok(path)
  }

  fn expire(&self, run: RunId) {
    let approvals = self
      .log()
      .read()
      .pending_approvals()
      .filter(|(_, approval)| approval.run == Some(run))
      .map(|(id, _)| id)
      .collect::<Vec<ApprovalId>>();

    for id in approvals {
      self.log().record(&Event::ApprovalExpired {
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

  fn finish(&self, run: RunId, outcome: TurnOutcome) {
    let limited = matches!(outcome, TurnOutcome::Limited { .. });

    let finished = Self::finished(run, outcome);

    let result = self.log().commit(|state| {
      let held = if limited {
        Self::held(state, state.run(run)?.thread)
      } else {
        None
      };

      Ok(Commit::new().event(finished.clone()).events(held))
    });

    if let Err(error) = result {
      eprintln!(
        "error: failed to record {finished:?}: {}",
        ErrorChain(&error)
      );
    }
  }

  fn finish_task(
    state: &State,
    id: TaskId,
    waiting: &[Waiter],
  ) -> Option<Commit> {
    let task = state
      .tasks()
      .get(&id)
      .filter(|task| task.state == TaskState::Running)?;

    let (_, run) = state.task_run(task)?;

    let outcome = match &run.state {
      RunState::Cancelled
      | RunState::Completed {
        stop_reason: StopReason::Cancelled,
      } => TaskOutcome::Cancelled,
      RunState::Completed { .. } => TaskOutcome::Completed {
        result: Self::answer(run)
          .unwrap_or_default()
          .chars()
          .take(Self::ANSWER)
          .collect(),
      },
      RunState::Failed { message } | RunState::Limited { message, .. } => {
        TaskOutcome::Failed {
          message: message.clone(),
        }
      }
      RunState::Queued | RunState::Running => return None,
    };

    let harness = state
      .threads()
      .get(&task.parent)
      .filter(|parent| {
        parent.is_open()
          && !waiting
            .iter()
            .any(|waiter| waiter.task == id && waiter.present(state))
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
            mode: SendMode::Queue,
            origin: Origin::Task { task: id },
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
      .log()
      .read()
      .tasks()
      .iter()
      .filter(|(_, task)| task.state == TaskState::Running)
      .map(|(id, _)| *id)
      .collect::<Vec<TaskId>>();

    for id in running {
      if let Err(error) = self.log().commit(|state| {
        Ok(Self::finish_task(state, id, &waiting).unwrap_or_default())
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
      TurnOutcome::Limited { message, resets } => Event::RunLimited {
        id: run,
        message,
        resets,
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
    let automation = state.automation(id)?;

    let AutomationSpec {
      harness,
      prompt,
      schedule,
      ..
    } = &automation.spec;

    let next = match due {
      Some(due) => schedule.advance(due, now, &Local),
      None if automation.paused() => None,
      None => schedule.next(now, &Local),
    };

    let home = state.home(automation);

    self.admit(state, &automation.spec, home)?;

    let (thread, commit) = home.map_or_else(
      || self.adopt(state, command, id, &automation.spec),
      |thread| (thread, Commit::new()),
    );

    let (run, queued) = Self::queued(
      command,
      thread,
      harness.clone(),
      Prompt {
        attachments: Vec::new(),
        mode: SendMode::Queue,
        origin: Origin::Automation { automation: id },
        text: prompt.clone(),
      },
    );

    let commit = commit
      .and(queued)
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
    match self.0.streams.flush(run) {
      Err(error) => {
        eprintln!("error: failed to flush run `{run}`: {}", ErrorChain(&error));
      }
      Ok(false) => {}
      Ok(true) => self.queue_summaries(run),
    }
  }

  async fn follow(self) {
    let mut interval = tokio::time::interval(self.0.timing.poll);

    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    let mut seen = BTreeMap::new();

    loop {
      interval.tick().await;
      self.0.worktrees.follow(&mut seen).await;
    }
  }

  async fn fork_thread(
    &self,
    command: CommandId,
    thread: ThreadId,
    run: Option<RunId>,
  ) -> Result<ThreadId> {
    let source = self.log().thread(thread)?;

    let (run, checkpoint) = Self::forking(&self.log().read(), thread, run)?;

    let base = match &checkpoint {
      Some(checkpoint) => {
        Repository::open(&self.log().project(source.project)?.root)
          .await?
          .resolve(&format!("{checkpoint}^"))
          .await?
      }
      None => Repository::head(&source.worktree).await?,
    };

    let id = ThreadId::generate();

    self.log().decide(|state| {
      Self::forking(state, thread, Some(run))?;

      let request = WorktreeRequest {
        base: Some(base),
        checkpoint,
        fetch: None,
      };

      Ok((
        id,
        Commit::new()
          .event(Event::ThreadCreated {
            id,
            parent: None,
            pending: true,
            project: source.project,
            title: format!("{} fork", source.title),
            worktree: self.0.worktrees.path(id),
          })
          .and(Self::requested(command, id, request))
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

    let run = state.thread_run(thread, id)?;

    ensure!(!run.rewound, error::RunRewound { id });

    Ok((id, run.end.clone()))
  }

  pub fn harness_infos(&self) -> Vec<HarnessInfo> {
    self.0.harnesses.infos(self.log().read().settings())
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
    } = self.log().thread(thread)?;

    Ok(
      harness
        .unwrap_or_else(|| self.log().read().settings().harness(Some(project))),
    )
  }

  fn held(state: &State, thread: ThreadId) -> Option<Event> {
    if state.queue(thread).is_empty() || state.threads()[&thread].paused() {
      return None;
    }

    Some(Event::QueuePaused { thread })
  }

  fn history(
    state: &State,
    thread: ThreadId,
    since: Option<RunId>,
  ) -> Option<String> {
    let conversation = state.conversation(thread);

    let inherited = conversation
      .iter()
      .take_while(|(_, run)| run.thread != thread)
      .count();

    let (inherited, own) = conversation.split_at(inherited);

    let source = state
      .threads()
      .get(&thread)
      .and_then(|thread| thread.fork.as_ref())
      .filter(|fork| fork.side);

    let since_forked = source
      .into_iter()
      .flat_map(|fork| {
        state
          .runs_of(fork.thread)
          .filter(|(id, run)| !run.rewound && !fork.runs.contains(id))
      })
      .collect::<Vec<(RunId, &Run)>>();

    let turns = inherited
      .iter()
      .chain(&since_forked)
      .chain(own)
      .copied()
      .skip_while(|(id, _)| since.is_some_and(|since| since != *id))
      .map(|(_, run)| run)
      .filter(|run| {
        matches!(
          run.state,
          RunState::Completed { .. }
            | RunState::Failed { .. }
            | RunState::Limited { .. }
            | RunState::Running
        )
      })
      .map(|run| HandoffTurn {
        messages: run
          .transcript
          .items()
          .iter()
          .filter_map(|item| match item {
            Item::Message { text } => Some(text.as_str()),
            Item::Compaction { .. }
            | Item::Plan { .. }
            | Item::Retry(_)
            | Item::Thought { .. }
            | Item::ToolCall { .. } => None,
          })
          .collect(),
        prompt: if run.origin == Origin::Harness {
          ""
        } else {
          &run.prompt
        },
        running: run.state == RunState::Running,
      })
      .collect::<Vec<HandoffTurn>>();

    if turns.is_empty() {
      return None;
    }

    Some(
      Handoff {
        side: source.is_some(),
        turns,
      }
      .render(),
    )
  }

  async fn idle(&self, thread: ThreadId) {
    self
      .log()
      .until(|state| state.running(thread).is_none())
      .await;
  }

  fn keep(&self, task: impl Future<Output = ()> + Send + 'static) {
    let orchestrator = self.clone();

    let task = tokio::spawn(task);

    tokio::spawn(async move {
      task.await.ok();
      orchestrator.fail(Failure::Internal);
    });
  }

  pub fn keep_awake(
    &self,
    hold: impl Fn() -> io::Result<Process> + Send + 'static,
  ) {
    let mut state = self.state();

    let awake = |state: &State| {
      state.settings().keep_awake()
        && state
          .runs()
          .values()
          .any(|run| run.state == RunState::Running)
    };

    tokio::spawn(async move {
      while state.wait_for(awake).await.is_ok() {
        let process = hold()
          .inspect_err(|error| {
            eprintln!(
              "error: failed to keep the computer awake: {}",
              ErrorChain(error)
            );
          })
          .ok();

        state.wait_for(|state| !awake(state)).await.ok();

        if let Some(mut process) = process {
          process.kill().await.ok();
        }
      }
    });
  }

  async fn landing(
    worktree: &Utf8Path,
    checkout: bool,
    agreed: Option<&str>,
    publish: Publish,
  ) -> Result<Option<String>> {
    if checkout && let Some(operation) = Repository::operation(worktree).await?
    {
      return error::CheckoutInProgress {
        operation,
        path: worktree,
      }
      .fail();
    }

    let branch = Repository::branch(worktree).await?;

    if let Some(agreed) = agreed {
      ensure! {
        branch.as_deref() == Some(agreed),
        error::BranchMoved { branch: agreed, path: worktree },
      }
    }

    let Some(current) = &branch else {
      ensure!(!checkout, error::CheckoutDetached { path: worktree });
      return Ok(None);
    };

    if Repository::open(worktree).await?.trunk().await?.as_ref()
      == Some(current)
    {
      ensure! {
        publish != Publish::PullRequest,
        error::PullRequestDefault { branch: current },
      }

      ensure! {
        agreed.is_some(),
        error::BranchDefault { branch: current, path: worktree },
      }
    }

    Ok(branch)
  }

  fn live(&self, thread: ThreadId) -> Option<SessionId> {
    self
      .running_sessions(thread)
      .into_iter()
      .find(|id| self.0.sessions.contains(*id))
  }

  fn lock(state: &State, thread: ThreadId, harness: &HarnessName) -> Result {
    let current = state.thread(thread)?;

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

  pub(crate) fn log(&self) -> &Arc<Log> {
    &self.0.log
  }

  fn mark_unread(&self, thread: ThreadId) -> Result {
    if self.log().thread(thread)?.viewed.is_none() {
      return Ok(());
    }

    self.log().append(Event::ThreadUnread { id: thread })
  }

  async fn message(
    &self,
    command: CommandId,
    from: ThreadId,
    thread: ThreadId,
    text: String,
    interrupt: bool,
  ) -> Result<RunId> {
    let harness = self
      .log()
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
          mode: if interrupt {
            SendMode::Steer
          } else {
            SendMode::Queue
          },
          origin: Origin::Agent { thread: from },
          text,
        },
      )
      .await
  }

  pub(crate) fn move_run(&self, id: RunId, before: Option<RunId>) -> Result {
    self.log().commit(|state| {
      Self::unsteered(state, id)?;

      Ok(Commit::new().event(Event::RunMoved { before, id }))
    })
  }

  fn next(state: &State) -> Option<Timestamp> {
    state
      .automations()
      .values()
      .filter_map(Automation::next)
      .chain(state.threads().values().filter_map(Thread::resuming))
      .chain(state.threads().values().filter_map(Thread::snoozed))
      .min()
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

    let log = Arc::new(Log::open(&data.join(Self::DATABASE))?);

    let harnesses = Harnesses::load(data, builtins, driver, log.clone())?;

    Ok(Self(Arc::new(Inner {
      data: data.into(),
      failed: watch::Sender::default(),
      gh: Mutex::new(Gh::program("gh")),
      harnesses: Arc::new(harnesses),
      log: log.clone(),
      monitor: Monitor::default(),
      rewinding: Mutex::default(),
      sessions: Sessions::default(),
      streams: Streams::new(log.clone()),
      summaries: Summaries::default(),
      timing,
      tools: OnceLock::new(),
      transports: OnceLock::new(),
      waiting: Mutex::default(),
      worktrees: Worktrees::new(data, log, timing),
    })))
  }

  fn open_automation(
    &self,
    command: CommandId,
    id: AutomationId,
  ) -> Result<ThreadId> {
    self.log().decide(|state| {
      let automation = state.automation(id)?;

      if let Some(thread) = state.home(automation) {
        return Ok((thread, Commit::new()));
      }

      let (thread, commit) = self.adopt(state, command, id, &automation.spec);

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

    if let Some(id) = existing(&self.log().read()) {
      return Ok(id);
    }

    let _paused = self.0.worktrees.pause_changes(root).await;

    ensure! {
      Repository::head(root).await.is_ok(),
      error::RepositoryEmpty { path: root },
    }

    self.log().decide(|state| {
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
    if let Some(id) = self.log().read().scratch() {
      return Ok(id);
    }

    let root = self.0.data.join(Self::SCRATCH);

    Repository::init(&root).await?;

    self.log().decide(|state| {
      if let Some(id) = state.scratch() {
        return Ok((id, Commit::new()));
      }

      let id = ProjectId::generate();

      Ok((id, Commit::new().event(Event::ScratchCreated { id, root })))
    })
  }

  fn pause_automation(&self, id: AutomationId, paused: bool) -> Result {
    if paused {
      return self.log().append(Event::AutomationPaused { id });
    }

    self.log().commit(|state| {
      let next = Self::upcoming(&state.automation(id)?.spec.schedule)?;

      Ok(Commit::new().event(Event::AutomationResumed { id, next }))
    })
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
      (Ok(events), _) => {
        self.log().settle(events, Settle::Done { id: claim.id })
      }
      (Err(error), Some(delay)) => self.log().retry(&claim, &error, delay),
      (Err(error), None) => {
        eprintln!("error: effect `{}` failed: {error}", claim.effect);

        self.log().settle(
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
  }

  fn phase(&self, thread: ThreadId, phase: CommitPhase) -> Result {
    self
      .log()
      .append(Event::WorktreeCommitPhase { phase, thread })
  }

  fn pin_thread(&self, id: ThreadId, pinned: bool) -> Result {
    self.log().append(if pinned {
      Event::ThreadPinned { id }
    } else {
      Event::ThreadUnpinned { id }
    })
  }

  pub fn probe(&self) {
    self.0.harnesses.watch();
  }

  fn prompts(&self, id: ThreadId) -> String {
    self
      .log()
      .read()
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
    remote: Option<&String>,
    github: &GitHub<'_>,
  ) -> Result<PullRequest> {
    if let Some(pull_request) = github.existing().await? {
      return Ok(pull_request);
    }

    self.phase(id, CommitPhase::Describing)?;

    let base = github.default_branch().await?;

    let shared = match remote {
      Some(remote) => {
        Repository::merge_base(&thread.worktree, &format!("{remote}/{base}"))
          .await
          .ok()
      }
      None => None,
    };

    let from = shared.as_deref().or(thread.base.as_deref());

    let (commits, stat, patch) =
      Repository::summary(&thread.worktree, from.unwrap_or("HEAD")).await?;

    let prompt = PullRequestPrompt {
      base: &base,
      commits: &commits,
      head: thread.branch.as_deref().unwrap_or("HEAD"),
      patch: patch.as_deref(),
      stat: &stat,
      thread: &self.prompts(id),
    }
    .render();

    let content = match self.0.harnesses.write(thread, prompt).await {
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

  async fn pull_request_status(&self, id: ThreadId) -> Result {
    let Thread {
      pull_request,
      worktree,
      ..
    } = self.log().thread(id)?;

    let Some(pull_request) = pull_request else {
      return Ok(());
    };

    if !worktree.exists() {
      return Ok(());
    }

    let gh = self.0.gh.lock().unwrap().clone();

    let github = GitHub {
      gh: &gh,
      timeout: self.0.timing.fetch,
      worktree: &worktree,
    };

    let status = github.status(&pull_request.url).await?;

    self.log().commit(|state| {
      let changed =
        state
          .thread(id)?
          .pull_request
          .as_ref()
          .is_some_and(|current| {
            current.url == pull_request.url && current.status != Some(status)
          });

      Ok(Commit::new().events(
        changed.then_some(Event::PullRequestChanged { status, thread: id }),
      ))
    })
  }

  async fn pull_worktree(&self, id: ThreadId, worktree: &Utf8Path) -> Result {
    ensure!(!self.log().read().active(id), error::PullRunning { id });

    let lease = self.0.worktrees.lease(id).await?;

    ensure!(!Repository::dirty(worktree).await?, error::PullUncommitted);

    Repository::tracking(worktree)
      .await?
      .context(error::NoUpstream)?;

    self.phase(id, CommitPhase::Pulling)?;

    self
      .0
      .worktrees
      .fetch(&Repository::open(worktree).await?, "HEAD")
      .await?;

    let upstream = Repository::tracking(worktree)
      .await?
      .context(error::NoUpstream)?;

    ensure!(!upstream.diverged(), error::PullDiverged);

    if upstream.behind > 0 {
      Repository::fast_forward(worktree).await?;
    }

    drop(lease);

    Ok(())
  }

  async fn push_worktree(
    &self,
    id: ThreadId,
    worktree: &Utf8Path,
    agreed: Option<&str>,
  ) -> Result {
    let checkout = self.log().read().in_checkout(id);

    let branch =
      Self::landing(worktree, checkout, agreed, Publish::Push).await?;

    let landing = branch.as_deref().filter(|_| checkout);

    let repository = Repository::open(worktree).await?;

    let remote = match landing {
      Some(branch) => repository.remote_of(branch).await?,
      None => repository.remote().await?,
    }
    .context(error::NoRemote { id })?;

    self.phase(id, CommitPhase::Pushing)?;

    Repository::push(worktree, &remote, landing, self.0.timing.network).await?;

    self.sync_pull_request(id).await;

    Ok(())
  }

  fn queue(
    &self,
    command: CommandId,
    thread: ThreadId,
    harness: HarnessName,
    prompt: Prompt,
  ) -> Result<RunId> {
    self.log().decide(|state| {
      self.0.harnesses.get(state.settings(), &harness)?;

      Self::lock(state, thread, &harness)?;

      let reopened = Self::reopened(state, command, thread)?;

      let user = prompt.origin.is_user();

      let resumed = if user && state.threads()[&thread].paused() {
        Self::resumed(state, command, thread)?
      } else {
        Commit::new()
      };

      let titled = user && Self::untitled(state, thread, &prompt);

      let (run, queued) =
        Self::queued(command, thread, harness.clone(), prompt);

      let title = titled.then(|| {
        Effect::Title {
          harness,
          run,
          thread,
        }
        .enqueue(command)
      });

      Ok((
        run,
        reopened
          .and(resumed)
          .and(queued)
          .effects(title)
          .receipt(command, &Response::RunQueued { run }),
      ))
    })
  }

  fn queue_suggestion(&self, id: RunId) {
    let result = self.log().commit(|state| {
      let suggest = state.suggestible(id).then(|| {
        Effect::Suggest {
          run: id,
          thread: state.runs()[&id].thread,
        }
        .enqueue(CommandId::generate())
      });

      Ok(Commit::new().effects(suggest))
    });

    if let Err(error) = result {
      eprintln!(
        "error: failed to queue a suggestion after run `{id}`: {}",
        ErrorChain(&error)
      );
    }
  }

  fn queue_summaries(&self, id: RunId) {
    let thread = {
      let state = self.log().read();

      if Self::summarizable(&state, id).is_empty() {
        return;
      }

      state.runs()[&id].thread
    };

    if !self.0.summaries.enqueue(id) {
      return;
    }

    let summarize = Effect::Summarize { run: id, thread };

    let commit = Commit::new().effect(summarize.enqueue(CommandId::generate()));

    if let Err(error) = self.log().commit(|_| Ok(commit)) {
      eprintln!(
        "error: failed to queue summaries of run `{id}`: {}",
        ErrorChain(&error)
      );

      self.0.summaries.dequeue(id);
    }
  }

  fn queued(
    command: CommandId,
    thread: ThreadId,
    harness: HarnessName,
    Prompt {
      attachments,
      mode,
      origin,
      text,
    }: Prompt,
  ) -> (RunId, Commit) {
    let run = RunId::generate();

    (
      run,
      Commit::new()
        .effect(
          Effect::StartTurn {
            harness,
            run,
            thread,
          }
          .enqueue(command),
        )
        .event(Event::RunQueued {
          attachments,
          fresh: mode == SendMode::Fresh,
          id: run,
          origin,
          prompt: text,
          steer: mode == SendMode::Steer,
          thread,
        }),
    )
  }

  async fn react(self) {
    let mut state = self.state();

    let mut ended = self
      .log()
      .read()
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

  fn refresh(&self, ended: &mut HashSet<RunId>) {
    let runs = self
      .log()
      .read()
      .runs()
      .iter()
      .filter(|(id, run)| !run.state.is_active() && ended.insert(**id))
      .map(|(id, run)| (*id, run.thread))
      .collect::<Vec<(RunId, ThreadId)>>();

    for (run, _) in &runs {
      self.queue_summaries(*run);
      self.queue_suggestion(*run);
    }

    let threads = runs
      .into_iter()
      .map(|(_, thread)| thread)
      .collect::<BTreeSet<ThreadId>>();

    for thread in threads {
      let orchestrator = self.clone();

      tokio::spawn(async move {
        if let Err(error) = orchestrator.0.worktrees.refresh(thread).await {
          eprintln!(
            "error: failed to diff thread `{thread}`: {}",
            ErrorChain(&error)
          );
        }
      });
    }
  }

  async fn remove_project(
    &self,
    command: CommandId,
    id: ProjectId,
    force: bool,
  ) -> Result {
    let root = self.log().project(id)?.root;

    let threads = |state: &State| {
      state
        .threads_of(id)
        .map(|(thread, _)| thread)
        .collect::<Vec<ThreadId>>()
    };

    let automations = |state: &State| {
      state
        .automations_of(id)
        .map(|(automation, _)| Event::AutomationDeleted { id: automation })
        .collect::<Vec<Event>>()
    };

    {
      let state = self.log().read();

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
      .end_threads(threads, |state, threads| {
        Commit::new()
          .effects(threads.iter().map(|thread| {
            Effect::DeleteWorktree {
              root: root.clone(),
              thread: *thread,
              worktree: state.threads()[thread].worktree.clone(),
            }
            .enqueue(command)
          }))
          .events(
            threads
              .iter()
              .map(|thread| Event::ThreadDeleted { id: *thread }),
          )
          .events(automations(state))
          .event(Event::ProjectRemoved { id })
      })
      .await
  }

  fn rename_thread(&self, id: ThreadId, title: &str) -> Result {
    self.log().append(Event::ThreadRenamed {
      id,
      title: title.trim().into(),
    })
  }

  pub(crate) fn reopen_thread(
    &self,
    command: CommandId,
    id: ThreadId,
  ) -> Result {
    self
      .log()
      .commit(|state| Self::reopening(state, command, id))
  }

  fn reopened(
    state: &State,
    command: CommandId,
    thread: ThreadId,
  ) -> Result<Commit> {
    let current = state.thread(thread)?;

    if !current.is_open() {
      return Self::reopening(state, command, thread);
    }

    match current.worktree_state {
      WorktreeState::Adding
      | WorktreeState::Ready
      | WorktreeState::Removed
      | WorktreeState::Setup { .. } => Ok(Commit::new()),
      WorktreeState::Cancelled | WorktreeState::Failed { .. } => Ok(
        Commit::new()
          .effect(Self::adding(state, command, thread)?)
          .event(Event::WorktreeRetried { thread }),
      ),
    }
  }

  fn reopening(
    state: &State,
    command: CommandId,
    thread: ThreadId,
  ) -> Result<Commit> {
    Ok(
      Commit::new()
        .effect(Self::adding(state, command, thread)?)
        .event(Event::ThreadReopened { id: thread }),
    )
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

  fn requested(
    command: CommandId,
    thread: ThreadId,
    request: WorktreeRequest,
  ) -> Commit {
    let add = Effect::AddWorktree {
      request: request.clone(),
      thread,
    };

    Commit::new()
      .effect(add.enqueue(command))
      .event(Event::WorktreeRequested { request, thread })
  }

  async fn resolve(
    &self,
    id: ApprovalId,
    response: ApprovalResponse,
  ) -> Result {
    let session = self
      .log()
      .read()
      .approvals()
      .get(&id)
      .map(|approval| approval.session);

    self.log().append(Event::ApprovalResolved {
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
    options: &[ConfigOption],
  ) -> Result {
    let mut choices = self
      .log()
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
      let (_guard, session) = self.configuring(id).await?;

      let (value, options) = {
        let state = self.log().read();

        (
          state.thread(thread)?.config.get(&choice).cloned(),
          state.sessions()[&id].options.clone(),
        )
      };

      let Some(value) = value else {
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
        Ok(options) => {
          self
            .log()
            .append(Event::SessionConfigured { id, options })?;
        }
      }
    }

    Ok(())
  }

  pub(crate) fn resume(&self, command: CommandId, thread: ThreadId) -> Result {
    self
      .log()
      .commit(|state| Self::resumed(state, command, thread))
  }

  pub(crate) fn resume_limited(
    &self,
    command: CommandId,
    thread: ThreadId,
    when: ResumeWhen,
  ) -> Result {
    self.log().commit(|state| {
      state.thread(thread)?;

      let (_, limit) = state
        .limit(thread)
        .context(error::NotLimited { id: thread })?;

      match (when, limit) {
        (ResumeWhen::AtReset, UsageLimit::Resets { at }) => {
          Ok(Commit::new().event(Event::QueueResuming { at, thread }))
        }
        (ResumeWhen::AtReset, UsageLimit::Resuming { .. }) => Ok(Commit::new()),
        (ResumeWhen::AtReset, UsageLimit::Unknown) => {
          error::ResetUnknown { id: thread }.fail()
        }
        (ResumeWhen::Never, UsageLimit::Resuming { .. }) => {
          Ok(Commit::new().event(if state.queue(thread).is_empty() {
            Event::QueueResumed { thread }
          } else {
            Event::QueuePaused { thread }
          }))
        }
        (
          ResumeWhen::Never,
          UsageLimit::Resets { .. } | UsageLimit::Unknown,
        ) => error::NotResuming { id: thread }.fail(),
        (ResumeWhen::Now, _) => Self::continued(state, command, thread),
      }
    })
  }

  fn resumed(
    state: &State,
    command: CommandId,
    thread: ThreadId,
  ) -> Result<Commit> {
    let current = state.thread(thread)?;

    ensure!(current.paused(), error::QueueNotPaused { id: thread });

    let turns = current.harness.iter().flat_map(|harness| {
      state.queue(thread).into_iter().map(|(run, _)| {
        Effect::StartTurn {
          harness: harness.clone(),
          run,
          thread,
        }
        .enqueue(command)
      })
    });

    Ok(
      Commit::new()
        .effects(turns)
        .event(Event::QueueResumed { thread }),
    )
  }

  pub(crate) async fn rewind(
    &self,
    command: CommandId,
    run: RunId,
    files: bool,
  ) -> Result {
    let (sender, receiver) = oneshot::channel();

    self.0.rewinding.lock().unwrap().insert(command, sender);

    self
      .log()
      .commit(|state| {
        let target = state.run(run)?;

        ensure!(!target.rewound, error::RunRewound { id: run });

        let thread = target.thread;

        ensure! {
          !files || !state.worktree_busy(thread),
          error::WorktreeShared { id: thread },
        }

        ensure! {
          !files || !state.side_chat_conflict(thread),
          error::WorktreeSideChat { id: thread },
        }

        let path = &state.thread(thread)?.worktree;

        ensure! {
          !files || self.0.worktrees.own(state, None, path).is_some(),
          error::WorktreeNotOwned { path },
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

        Ok(
          Commit::new()
            .effect(effect.enqueue(command))
            .event(Event::ThreadRewound { run, thread }),
        )
      })
      .inspect_err(|_| {
        self.0.rewinding.lock().unwrap().remove(&command);
      })?;

    match receiver.await {
      Ok(Err(message)) => error::Rewind { message }.fail(),
      Ok(Ok(())) | Err(_) => Ok(()),
    }
  }

  fn rotate(path: &Utf8Path, limit: u64) -> io::Result<bool> {
    let mut log =
      match std::fs::File::options().read(true).write(true).open(path) {
        Ok(log) => log,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
          return Ok(false);
        }
        Err(error) => return Err(error),
      };

    let len = log.metadata()?.len();

    if len <= limit {
      return Ok(false);
    }

    log.seek(SeekFrom::Start(len - limit))?;

    io::copy(&mut log, &mut std::fs::File::create(format!("{path}.1"))?)?;

    log.set_len(0)?;

    Ok(true)
  }

  fn run_automation(
    &self,
    command: CommandId,
    id: AutomationId,
  ) -> Result<(ThreadId, RunId)> {
    self
      .log()
      .decide(|state| self.fire(state, command, id, None, Timestamp::now()))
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
    self.log().read().session_run(session).map(|(id, _)| id)
  }

  fn running_sessions(&self, thread: ThreadId) -> Vec<SessionId> {
    self
      .log()
      .read()
      .live_sessions(thread)
      .map(|(id, _)| id)
      .collect()
  }

  async fn schedule(self) {
    let mut state = self.state();

    loop {
      let now = Timestamp::now();

      self.tick(now);

      let next = Self::next(&state.borrow());

      let delay = match next {
        Some(next) if next <= now => self.0.timing.poll,
        Some(next) => next.saturating_duration_since(now).min(Self::TICK),
        None => Self::TICK,
      };

      tokio::time::timeout(
        delay,
        state.wait_for(|state| Self::next(state) != next),
      )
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
    mode: SendMode,
  ) -> Result<RunId> {
    Self::sendable(&text, &attachments)?;

    self
      .deliver(
        command,
        thread,
        harness,
        Prompt {
          attachments,
          mode,
          origin: Origin::User,
          text,
        },
      )
      .await
  }

  fn sendable(text: &str, attachments: &[Attachment]) -> Result {
    ensure! {
      !text.trim().is_empty() || !attachments.is_empty(),
      error::PromptEmpty,
    }

    let sizes = attachments
      .iter()
      .map(|attachment| {
        attachment
          .path()
          .metadata()
          .ok()
          .filter(std::fs::Metadata::is_file)
          .map(|metadata| (attachment, metadata.len()))
          .context(error::AttachmentNotFound {
            attachment: attachment.clone(),
          })
      })
      .collect::<Result<Vec<(&Attachment, u64)>>>()?;

    Ok(Attachment::admit(sizes)?)
  }

  pub fn serve(&self, tools: Option<Arc<dyn ToolServer>>) {
    assert!(self.0.tools.set(tools).is_ok(), "already serving");

    self.keep(self.clone().work());

    self.keep(self.clone().react());

    self.keep(self.clone().follow());

    self.keep(self.clone().schedule());

    self.keep(self.clone().sweep());

    self.keep(self.clone().sync_pull_requests());

    self.tidy(Timestamp::now());

    self.keep(self.clone().tidy_daily());
  }

  fn session(&self, id: SessionId) -> Result<Arc<dyn Session>> {
    self
      .0
      .sessions
      .get(id)
      .context(error::SessionNotLive { id })
  }

  fn session_over(&self, id: SessionId) -> Result {
    self.log().commit(|state| {
      let run = state
        .session_run(id)
        .map(|(run, _)| Self::finished(run, TurnOutcome::session_ended()));

      Ok(Commit::new().events(run).event(Event::SessionEnded { id }))
    })
  }

  async fn settle(&self, id: ThreadId, now: Timestamp) -> Result {
    let lease = self.log().decide(|state| {
      let lease = if state.settles(id, now) {
        self.0.worktrees.take(&state.thread(id)?.worktree)
      } else {
        None
      };

      Ok((lease, Commit::new()))
    })?;

    let Some(_lease) = lease else {
      return Ok(());
    };

    for session in self.running_sessions(id) {
      self.end(session).await;
    }

    self.log().commit(|state| {
      Ok(if state.settles(id, now) {
        Commit::new().event(Event::ThreadClosed { id })
      } else {
        Commit::new()
      })
    })
  }

  async fn settle_inactive(&self, now: Timestamp) {
    let inactive = {
      let state = self.log().read();

      state
        .threads()
        .keys()
        .copied()
        .filter(|id| state.settles(*id, now))
        .collect::<Vec<ThreadId>>()
    };

    for id in inactive {
      if let Err(error) = self.settle(id, now).await {
        eprintln!(
          "error: failed to settle thread `{id}`: {}",
          ErrorChain(&error)
        );
      }
    }
  }

  fn since(state: &State, thread: ThreadId, run: RunId) -> Option<RunId> {
    match state.runs().get(&run) {
      Some(Run { fresh: true, .. }) => Some(run),
      _ => state.since(thread),
    }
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

  fn snooze_thread(&self, id: ThreadId, until: Option<Timestamp>) -> Result {
    self.log().append(match until {
      Some(until) => Event::ThreadSnoozed { id, until },
      None => Event::ThreadWoke { id },
    })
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

    let turn = self.log().decide(|state| {
      let refuse = |start| Ok((Err(start), Commit::new()));

      let Some((current, thread)) = state
        .sessions()
        .get(&session)
        .filter(|session| session.state == SessionState::Running)
        .and_then(|session| {
          Some((session, state.threads().get(&session.thread)?))
        })
      else {
        return refuse(Start::Over);
      };

      if state.session_run(session).is_some() {
        return refuse(Start::Busy);
      }

      if self.0.worktrees.leased(&thread.worktree) {
        return refuse(Start::Leased(thread.worktree.clone()));
      }

      let turn = match state.runs().get(&run) {
        Some(queued) if queued.state == RunState::Queued => TurnInput {
          attachments: queued.attachments.clone(),
          run,
          text: queued.prompt.clone(),
        },
        Some(_) => return refuse(Start::Withdrawn),
        None => TurnInput {
          attachments,
          run,
          text: text.into(),
        },
      };

      if current.since != Self::since(state, current.thread, run) {
        return refuse(Start::Stale);
      }

      let started = Event::RunStarted {
        id: run,
        prompt: turn.text.clone(),
        session,
      };

      Ok((Ok(turn), Commit::new().event(started)))
    })?;

    let turn = match turn {
      Err(start) => return Ok(start),
      Ok(turn) => turn,
    };

    if live.start_turn(turn).is_err() {
      self.log().append(Event::RunFailed {
        id: run,
        message: "session supervisor exited".into(),
        transcript: Transcript::default(),
      })?;
    }

    Ok(Start::Started)
  }

  #[cfg(any(test, feature = "fixture"))]
  pub async fn start_session(
    &self,
    thread: ThreadId,
    harness: &HarnessName,
  ) -> Result<SessionId> {
    self
      .log()
      .until(|state| {
        state
          .threads()
          .get(&thread)
          .is_none_or(|thread| !thread.worktree_state.pending())
      })
      .await;

    let since = self.log().read().since(thread);

    self
      .start_session_until(thread, harness, since, std::future::pending())
      .await
  }

  async fn start_session_until(
    &self,
    thread: ThreadId,
    harness: &HarnessName,
    since: Option<RunId>,
    abandon: impl Future<Output = ()>,
  ) -> Result<SessionId> {
    self
      .log()
      .until(|state| {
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
      .await;

    let Thread {
      harness: locked,
      project,
      worktree,
      ..
    } = self.0.worktrees.ensure(thread).await?;

    Self::lock(&self.log().read(), thread, harness)?;

    let harness = self
      .0
      .harnesses
      .get(self.log().read().settings(), harness)?;

    let (resume, history) = {
      let state = self.log().read();

      let resume = state
        .sessions()
        .values()
        .rfind(|session| {
          session.thread == thread
            && session.harness == harness.name
            && session.since == since
        })
        .and_then(|session| session.native.clone())
        .map(|native| Resume {
          cost: state.spent(&native),
          native,
        });

      (resume, Self::history(&state, thread, since))
    };

    let id = SessionId::generate();

    let grant = self
      .0
      .tools
      .get()
      .and_then(Option::as_ref)
      .map(|tools| Grant::issue(tools, project, thread, id, &harness));

    let open = self.0.harnesses.open(OpenSession {
      cwd: worktree,
      harness: harness.clone(),
      history,
      log: self.0.data.join(Self::LOGS).join(format!("{id}.log")),
      mcp: grant.as_ref().map(Grant::mcp),
      resume,
      servers: self.0.harnesses.servers(self.log().read().settings()),
    });

    let opened = tokio::select! {
      opened = open => opened,
      () = abandon => return error::SessionAbandoned { thread }.fail(),
    };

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
        self.log().append(Event::SessionStarted {
          capabilities: session.capabilities().clone(),
          harness: harness.name.clone(),
          id,
          native: Some(native),
          since,
          thread,
        })
      },
    )?;

    let stale = self
      .log()
      .read()
      .harnesses()
      .get(&harness.name)
      .is_some_and(|probe| probe.status != ProbeStatus::Ready);

    if stale {
      self.0.harnesses.check(harness.clone());
    }

    if !options.is_empty() {
      self.log().append(Event::SessionConfigured {
        id,
        options: options.clone(),
      })?;
    }

    if locked.is_none() {
      self.defaults(thread, &harness.name)?;
    }

    if let Err(error) = self.restore_choices(id, thread, &options).await {
      self.end(id).await;
      return Err(error);
    }

    Ok(id)
  }

  fn start_side_chat(
    &self,
    command: CommandId,
    source: ThreadId,
    text: String,
    attachments: Vec<Attachment>,
  ) -> Result<ThreadId> {
    let asked = !text.trim().is_empty() || !attachments.is_empty();

    if asked {
      Self::sendable(&text, &attachments)?;
    }

    self.log().decide(|state| {
      let current = state.thread(source)?;

      let harness = current
        .harness
        .clone()
        .context(error::ThreadNotStarted { id: source })?;

      self.0.harnesses.get(state.settings(), &harness)?;

      let thread = ThreadId::generate();

      let removed =
        current.is_open() && current.worktree_state == WorktreeState::Removed;

      let add = removed
        .then(|| Self::requested(command, thread, current.request.clone()));

      let title = if asked {
        PromptText::title(&text, &attachments)
      } else {
        Thread::SIDE_CHAT.into()
      };

      let created = Self::reopened(state, command, source)?
        .event(Event::ThreadCreated {
          id: thread,
          parent: Some(source),
          pending: removed,
          project: current.project,
          title,
          worktree: current.worktree.clone(),
        })
        .and(add.unwrap_or_default())
        .event(Event::SideChatStarted { id: thread });

      let asked = asked.then(|| {
        let (run, queued) = Self::queued(
          command,
          thread,
          harness.clone(),
          Prompt {
            attachments,
            mode: SendMode::Queue,
            origin: Origin::User,
            text,
          },
        );

        let title = state.settings().titles(Some(current.project)).then(|| {
          Effect::Title {
            harness,
            run,
            thread,
          }
          .enqueue(command)
        });

        queued.effects(title)
      });

      Ok((
        thread,
        created
          .and(asked.unwrap_or_default())
          .receipt(command, &Response::ThreadCreated { thread }),
      ))
    })
  }

  async fn start_turn(
    &self,
    thread: ThreadId,
    harness: &HarnessName,
  ) -> Vec<Event> {
    let run = loop {
      self.idle(thread).await;

      let (first, since) = {
        let state = self.log().read();

        if state.threads().get(&thread).is_some_and(Thread::paused) {
          return Vec::new();
        }

        let Some(first) = state.queue(thread).first().map(|(id, _)| *id) else {
          return Vec::new();
        };

        (first, Self::since(&state, thread, first))
      };

      let session = match self.live(thread) {
        Some(session) => Ok(session),
        None => match self
          .start_session_until(thread, harness, since, self.withdrawn(first))
          .await
        {
          Err(Error::SessionAbandoned { .. }) => return Vec::new(),
          session => session,
        },
      };

      let Some((run, prompt, attachments)) = self
        .log()
        .read()
        .queue(thread)
        .first()
        .map(|(id, run)| (*id, run.prompt.clone(), run.attachments.clone()))
      else {
        return Vec::new();
      };

      let started = match session {
        Ok(session) => {
          if let Err(error) = self.0.worktrees.checkpoint(thread, run).await {
            eprintln!(
              "error: failed to checkpoint run `{run}`: {}",
              ErrorChain(&error)
            );
          }

          let started = self.start(session, run, &prompt, attachments);

          if matches!(started, Ok(Start::Stale)) {
            self.end(session).await;
          }

          started
        }
        Err(error) => Err(error),
      };

      match started {
        Ok(Start::Busy | Start::Over | Start::Stale | Start::Withdrawn) => {}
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
      .log()
      .until(|state| {
        state
          .runs()
          .get(&run)
          .is_none_or(|run| run.state != RunState::Running)
      })
      .await;

    Vec::new()
  }

  pub fn state(&self) -> watch::Receiver<State> {
    self.log().watch()
  }

  async fn steer(&self, active: RunId, run: RunId) {
    let (session, turn) = {
      let state = self.log().read();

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

  pub(crate) async fn steer_run(
    &self,
    command: CommandId,
    id: RunId,
  ) -> Result {
    let active = self.log().decide(|state| {
      let thread = state.run(id)?.thread;

      let resumed = if state.thread(thread)?.paused() {
        Self::resumed(state, command, thread)?
      } else {
        Commit::new()
      };

      Ok((
        state.running(thread).map(|(active, _)| active),
        resumed.event(Event::RunSteered { id }),
      ))
    })?;

    if let Some(active) = active {
      self.steer(active, id).await;
    }

    Ok(())
  }

  async fn stop(&self, id: RunId) -> Result {
    self.log().commit(|state| {
      let run = state.run(id)?;

      ensure! {
        run.state == RunState::Running,
        error::RunNotRunning { id },
      }

      let thread = run.thread;

      Ok(Commit::new().events(Self::held(state, thread)))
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
    Ok(Subscription {
      setups: self.0.worktrees.tails(),
      ..self.0.streams.subscribe(after)?
    })
  }

  async fn suggest(&self, id: RunId) -> Result<Vec<Event>> {
    let (harness, project, prompt) = {
      let state = self.log().read();

      if !state.suggestible(id) {
        return Ok(Vec::new());
      }

      let run = &state.runs()[&id];

      let thread = state.thread(run.thread)?;

      let Some(answer) = Self::answer(run) else {
        return Ok(Vec::new());
      };

      let Some(harness) = self.0.harnesses.generator(state.settings(), thread)
      else {
        return Ok(Vec::new());
      };

      let prompt = SuggestionPrompt {
        answer,
        message: &run.message(),
        prompt_len: Run::SUGGESTION_LEN,
      }
      .render();

      (harness, thread.project, prompt)
    };

    let reply = self
      .0
      .harnesses
      .generate(&harness, project, prompt, Self::SUGGESTION_TIMEOUT)
      .await?;

    let Some(prompt) = Reply(&reply).suggestion() else {
      return Ok(Vec::new());
    };

    self.log().commit(|state| {
      let suggested = state
        .suggestible(id)
        .then_some(Event::PromptSuggested { prompt, run: id });

      Ok(Commit::new().events(suggested))
    })?;

    Ok(Vec::new())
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
    self.0.summaries.dequeue(id);

    let (firsts, harness, project, prompt) = {
      let state = self.log().read();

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

      (
        groups[..count]
          .iter()
          .map(|group| group.start)
          .collect::<Vec<usize>>(),
        harness,
        thread.project,
        prompt.render(),
      )
    };

    if !self.0.summaries.request(id) {
      return Ok(Vec::new());
    }

    let reply = self
      .0
      .harnesses
      .generate(&harness, project, prompt, Self::SUMMARY_TIMEOUT)
      .await?;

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
            .log()
            .read()
            .sessions()
            .get(&id)
            .is_none_or(|session| session.commands != commands);

          if changed {
            self.log().record(&Event::SessionCommands { commands, id });
          }
        }
        ProviderEvent::Configured { options } => {
          self.log().record(&Event::SessionConfigured { id, options });
        }
        ProviderEvent::ItemDelta { event, run } => self.stream(id, run, event),
        ProviderEvent::Jobs { jobs } => {
          self.log().record(&Event::SessionJobs { id, jobs });
        }
        ProviderEvent::Quota { quota } => {
          let changed = {
            let state = self.log().read();

            state.sessions().get(&id).is_none_or(|session| {
              state
                .quotas()
                .get(&session.harness)
                .is_none_or(|entry| entry.quota != quota)
            })
          };

          if changed {
            self.log().record(&Event::QuotaUpdated {
              at: Timestamp::now(),
              quota,
              session: id,
            });
          }
        }
        ProviderEvent::RequestOpened { ask, request, run } => {
          let requested = self.log().commit(|state| {
            ensure! {
              state
                .session_run(id)
                .is_some_and(|(running, _)| running == run),
              error::RunNotRunning { id: run },
            }

            Ok(Commit::new().event(Event::ApprovalRequested {
              detail: ask.detail,
              id: request,
              input: ask.input,
              options: ask.options,
              session: id,
              title: ask.title,
            }))
          });

          if requested.is_err() {
            session
              .respond(request, ApprovalResponse::Declined)
              .await
              .ok();
          }
        }
        ProviderEvent::TurnEnded { outcome, run } => {
          self.end_turn(run).await;

          self.finish(run, outcome);
        }
        ProviderEvent::TurnStarted { notice, run } => {
          let notice =
            notice.unwrap_or_else(|| "Continued on its own".to_owned());

          self.wake(id, run, notice);
        }
        ProviderEvent::TurnSteered { next, outcome, run } => {
          self.end_turn(run).await;

          let finished = Self::finished(run, outcome);

          let thread = self
            .log()
            .read()
            .runs()
            .get(&next)
            .filter(|run| run.state == RunState::Queued)
            .map(|run| run.thread);

          let Some(thread) = thread else {
            self.log().record(&finished);
            continue;
          };

          if let Err(error) = self.0.worktrees.checkpoint(thread, next).await {
            eprintln!(
              "error: failed to checkpoint run `{next}`: {}",
              ErrorChain(&error)
            );
          }

          let started = self.log().commit(|state| {
            let started = state
              .runs()
              .get(&next)
              .filter(|run| run.state == RunState::Queued)
              .map(|run| Event::RunStarted {
                id: next,
                prompt: run.prompt.clone(),
                session: id,
              });

            Ok(Commit::new().event(finished.clone()).events(started))
          });

          if started.is_err() {
            self.log().record(&finished);
          }
        }
        ProviderEvent::Used { run, usage } => {
          self.log().record(&Event::UsageRecorded {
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

      self.settle_inactive(Timestamp::now()).await;

      if let Err(error) =
        self.0.worktrees.cleanup(CommandId::generate(), false).await
      {
        eprintln!(
          "error: failed to clean up worktrees: {}",
          ErrorChain(&error)
        );
      }
    }
  }

  async fn switch_branch(
    &self,
    id: ThreadId,
    branch: &str,
    create: bool,
  ) -> Result {
    let idle = || -> Result {
      let state = self.log().read();

      let thread = state.thread(id)?;

      let worktree = &thread.worktree;

      ensure! {
        thread.is_open() && thread.worktree_state == WorktreeState::Ready,
        error::WorktreeNotReady { id },
      }

      ensure! {
        !state.active(id) && !state.worktree_busy(id),
        error::SwitchRunning { id },
      }

      ensure! {
        !state.threads().values().any(|thread| {
          thread.worktree == *worktree
            && matches!(thread.commit, Some(CommitState::Committing { .. }))
        }),
        error::SwitchCommitting { id },
      }

      Ok(())
    };

    idle()?;

    let lease = self.0.worktrees.lease(id).await?;

    idle()?;

    let switched = Repository::switch(&lease, branch, create).await;

    drop(lease);

    if switched.is_ok() && !create {
      self.0.worktrees.switched(id).await?;
    } else {
      self.0.worktrees.refresh(id).await?;
    }

    switched
  }

  fn sync_changes(
    &self,
    command: CommandId,
    thread: ThreadId,
    branch: Option<String>,
    sync: SyncKind,
  ) -> Result {
    self.log().commit(|state| {
      let current = state.thread(thread)?;

      match sync {
        SyncKind::Pull => ensure! {
          !state.active(thread) && !state.worktree_busy(thread),
          error::PullRunning { id: thread },
        },
        SyncKind::Push => ensure! {
          current.remote.is_some(),
          error::NoRemote { id: thread },
        },
      }

      let effect = Effect::Sync {
        branch,
        sync,
        thread,
      };

      Ok(
        Commit::new()
          .effect(effect.enqueue(command))
          .event(Event::WorktreeSyncing { sync, thread })
          .receipt(command, &Response::Done),
      )
    })
  }

  async fn sync_pull_request(&self, id: ThreadId) {
    match self.pull_request_status(id).await {
      Ok(())
      | Err(
        Error::CommandStatus { .. }
        | Error::GitHubMissing { .. }
        | Error::Timeout { .. },
      ) => {}
      Err(error) => {
        eprintln!(
          "error: failed to read the pull request of thread `{id}`: {}",
          ErrorChain(&error)
        );
      }
    }
  }

  async fn sync_pull_requests(self) {
    let mut interval = tokio::time::interval(self.0.timing.pull_requests);

    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
      interval.tick().await;

      let threads = self
        .log()
        .read()
        .threads()
        .iter()
        .filter(|(_, thread)| {
          thread.is_open()
            && thread
              .pull_request
              .as_ref()
              .is_some_and(PullRequest::watched)
        })
        .map(|(id, _)| *id)
        .collect::<Vec<ThreadId>>();

      for thread in threads {
        self.sync_pull_request(thread).await;
      }
    }
  }

  async fn sync_worktree(
    &self,
    id: ThreadId,
    worktree: &Utf8Path,
    agreed: Option<&str>,
    sync: SyncKind,
  ) -> Result<Vec<Event>> {
    let synced = match sync {
      SyncKind::Pull => self.pull_worktree(id, worktree).await,
      SyncKind::Push => self.push_worktree(id, worktree, agreed).await,
    };

    self.0.worktrees.refresh(id).await?;

    synced?;

    let pushed = Repository::tracking(worktree)
      .await?
      .is_some_and(|upstream| upstream.ahead == 0);

    Ok(vec![Event::WorktreeSynced {
      commit: Repository::head(worktree).await?,
      pushed,
      thread: id,
    }])
  }

  fn thread_created(
    &self,
    state: &State,
    command: CommandId,
    project: ProjectId,
    title: &str,
    base: Option<(String, String)>,
    checkout: Option<Utf8PathBuf>,
  ) -> (ThreadId, Commit) {
    let id = ThreadId::generate();

    let (name, base) = base.unzip();

    let fetch = (checkout.is_none()
      && state.settings().start_from_remote(Some(project)))
    .then(|| name.unwrap_or_else(|| Self::HEAD.into()));

    let request = WorktreeRequest {
      base,
      checkpoint: None,
      fetch,
    };

    (
      id,
      Commit::new()
        .event(Event::ThreadCreated {
          id,
          parent: None,
          pending: true,
          project,
          title: title.into(),
          worktree: checkout.unwrap_or_else(|| self.0.worktrees.path(id)),
        })
        .and(Self::requested(command, id, request)),
    )
  }

  fn tick(&self, now: Timestamp) {
    let woke = self
      .log()
      .read()
      .threads()
      .iter()
      .filter(|(_, thread)| thread.snoozed().is_some_and(|until| until <= now))
      .map(|(id, _)| *id)
      .collect::<Vec<ThreadId>>();

    for id in woke {
      if let Err(error) = self.log().append(Event::ThreadWoke { id }) {
        eprintln!(
          "error: failed to wake thread `{id}`: {}",
          ErrorChain(&error)
        );
      }
    }

    let resuming = self
      .log()
      .read()
      .threads()
      .iter()
      .filter(|(_, thread)| thread.resuming().is_some_and(|at| at <= now))
      .map(|(id, _)| *id)
      .collect::<Vec<ThreadId>>();

    for id in resuming {
      let result = self.log().commit(|state| {
        if state.thread(id)?.resuming().is_none_or(|at| at > now) {
          return Ok(Commit::new());
        }

        Self::continued(state, CommandId::generate(), id)
      });

      if let Err(error) = result {
        eprintln!(
          "error: failed to resume thread `{id}`: {}",
          ErrorChain(&error)
        );
      }
    }

    let due = self
      .log()
      .read()
      .automations()
      .iter()
      .filter_map(|(id, automation)| {
        automation
          .next()
          .filter(|next| *next <= now)
          .map(|next| (*id, next))
      })
      .collect::<Vec<(AutomationId, Timestamp)>>();

    for (id, due) in due {
      let result = self
        .log()
        .commit(|state| {
          let Some(automation) = Self::due(state, id, due) else {
            return Ok(Commit::new());
          };

          let reason = if automation.spec.schedule.missed(now, &Local) {
            Self::MISSED
          } else if Self::waiting(state, id, automation) {
            Self::WAITING
          } else {
            let (_, commit) =
              self.fire(state, CommandId::generate(), id, Some(due), now)?;

            return Ok(commit);
          };

          Ok(Commit::new().event(Self::skipped(
            id,
            automation,
            due,
            now,
            reason.into(),
          )))
        })
        .or_else(|error| {
          self.log().commit(|state| {
            Ok(Commit::new().events(Self::due(state, id, due).map(
              |automation| {
                Self::skipped(
                  id,
                  automation,
                  due,
                  now,
                  ErrorChain(&error).to_string(),
                )
              },
            )))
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

  fn tidy(&self, now: Timestamp) {
    let old = OldLog::find(&self.log().read(), &self.0.data, now);

    match old {
      Ok(old) => {
        for log in old {
          if let Err(error) = std::fs::remove_file(&log.path) {
            eprintln!("error: failed to remove `{}`: {error}", log.path);
          }
        }
      }
      Err(error) => {
        eprintln!("error: failed to find old logs: {}", ErrorChain(&error));
      }
    }

    let path = self.0.data.join(Self::SERVE_LOG);

    if let Err(error) = Self::rotate(&path, Self::SERVE_LOG_LIMIT) {
      eprintln!("error: failed to rotate `{path}`: {error}");
    }
  }

  async fn tidy_daily(self) {
    let period = self.0.timing.logs;

    let mut interval =
      tokio::time::interval_at(tokio::time::Instant::now() + period, period);

    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
      interval.tick().await;

      self.tidy(Timestamp::now());
    }
  }

  async fn title(
    &self,
    id: ThreadId,
    harness: &HarnessName,
    run: RunId,
  ) -> Result<Vec<Event>> {
    let (harness, project, prompt) = {
      let state = self.log().read();

      let thread = state.thread(id)?;

      let run = state.run(run)?;

      let harness = state
        .settings()
        .text_harness(Some(thread.project))
        .unwrap_or_else(|| harness.clone());

      let attachments = run
        .attachments
        .iter()
        .map(|attachment| attachment.name().to_owned())
        .collect::<Vec<String>>();

      let harness = self.0.harnesses.get(state.settings(), &harness)?;

      let prompt = TitlePrompt {
        attachments: &attachments,
        message: &run.prompt,
        project: state
          .projects()
          .get(&thread.project)
          .map(|project| project.name.as_str()),
        title_len: Reply::TITLE_LEN,
      }
      .render();

      (harness, thread.project, prompt)
    };

    let reply = self
      .0
      .harnesses
      .generate(&harness, project, prompt, Self::TITLE_TIMEOUT)
      .await?;

    let title = Reply(&reply)
      .title()
      .context(error::TitleInvalid { reply })?;

    Ok(vec![Event::ThreadTitled { id, title }])
  }

  fn transports(&self) -> &'static [Transport] {
    self
      .0
      .transports
      .get()
      .copied()
      .unwrap_or(Transport::REMOTE)
  }

  fn unsteered(state: &State, id: RunId) -> Result {
    let run = state.run(id)?;

    ensure! {
      run.state != RunState::Queued
        || !run.steer
        || state.running(run.thread).is_none(),
      error::RunSteering { id },
    }

    Ok(())
  }

  fn untitled(state: &State, id: ThreadId, prompt: &Prompt) -> bool {
    state.threads().get(&id).is_some_and(|thread| {
      let unasked = thread.side_chat() && thread.title == Thread::SIDE_CHAT;

      let first =
        thread.title == PromptText::title(&prompt.text, &prompt.attachments);

      (unasked || first) && state.settings().titles(Some(thread.project))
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

  fn update_automation(
    &self,
    id: AutomationId,
    spec: AutomationSpec,
  ) -> Result {
    self.log().commit(|state| {
      let automation = state.automation(id)?;

      self.admit(state, &spec, state.home(automation))?;

      let next = if automation.paused() {
        None
      } else if automation.spec.schedule == spec.schedule {
        automation.next()
      } else {
        Self::upcoming(&spec.schedule)?
      };

      Ok(Commit::new().event(Event::AutomationUpdated { id, next, spec }))
    })
  }

  #[cfg(test)]
  fn use_gh(&self, gh: Gh) {
    *self.0.gh.lock().unwrap() = gh;
  }

  async fn vacant(path: &Utf8Path) -> Result {
    let mut entries = match tokio::fs::read_dir(path).await {
      Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
      entries => entries.context(error::FolderRead { path })?,
    };

    ensure! {
      entries
        .next_entry()
        .await
        .context(error::FolderRead { path })?
        .is_none(),
      error::FolderNotEmpty { path },
    }

    Ok(())
  }

  fn view_thread(&self, run: RunId, thread: ThreadId) -> Result {
    if self.log().thread(thread)?.viewed == Some(run) {
      return Ok(());
    }

    self.log().append(Event::ThreadViewed { run, thread })
  }

  pub async fn wait_task(&self, id: TaskId, timeout: Duration) -> Result<bool> {
    let waiter = Waiter::new(&self.log().read(), id)?;

    let waiting = Waiting::new(waiter, &self.0.waiting);

    tokio::time::timeout(
      timeout,
      self.log().until(|state| {
        !waiter.present(state)
          || state
            .tasks()
            .get(&id)
            .is_none_or(|task| task.outcome().is_some())
      }),
    )
    .await
    .ok();

    drop(waiting);

    let finished = {
      let state = self.log().read();

      state.task(id)?.outcome().is_some() && waiter.present(&state)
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
    let woken = self.log().commit(|state| {
      let Some(thread) =
        state.sessions().get(&session).map(|session| session.thread)
      else {
        return Ok(Commit::new());
      };

      let checkpoint = state
        .runs_of(thread)
        .rfind(|(_, run)| !run.state.is_active() && run.session.is_some())
        .and_then(|(_, run)| run.end.clone())
        .map(|checkpoint| Event::RunCheckpointed {
          checkpoint,
          id: run,
        });

      Ok(
        Commit::new()
          .event(Event::RunQueued {
            attachments: Vec::new(),
            fresh: false,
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
      )
    });

    if let Err(error) = woken {
      eprintln!("error: failed to start run `{run}`: {}", ErrorChain(&error));
    }
  }

  async fn withdrawn(&self, run: RunId) {
    self
      .log()
      .until(|state| {
        state
          .runs()
          .get(&run)
          .is_none_or(|run| run.state != RunState::Queued)
      })
      .await;
  }

  async fn work(self) {
    loop {
      match self.log().claim(self.0.timing.poll).await {
        Err(error) => {
          eprintln!("error: failed to claim effect: {}", ErrorChain(&error));
          self.fail(Failure::Database);
          break;
        }
        Ok(claim) => {
          tokio::spawn(self.clone().perform(claim));
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    indoc::{formatdoc, indoc},
    mikage_protocol::{
      Approval, ApprovalOption, ApprovalOptionKind, ApprovalState,
      AutomationState, Capabilities, Cleanup, CloneState, CommitState,
      CompactionState, ConfigOption, ConfigValue, ContextWindow, Cost, Fork,
      Open, Progress, QueueState, Quota, QuotaMeter, QuotaPool, Reduction,
      Retry, RetryState, Run, Scope, SettingValue, SlashCommand, StageKind,
      StageStatus, Support, ThreadState, Tokens, ToolCallStatus, ToolDetail,
      ToolKind, Usage,
    },
    mikage_provider::{DriverKind, Process, Spawner, Stderr, Versions},
    mikage_provider_acp::{Acp, fake::Fake},
    tempfile::TempDir,
  };

  const CANCELLED: RunState = RunState::Completed {
    stop_reason: StopReason::Cancelled,
  };

  const COMPLETED: RunState = RunState::Completed {
    stop_reason: StopReason::EndTurn,
  };

  #[tokio::test]
  async fn cancel() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let run = fixture.start().await.send("wait").await;

    run.says("wait").await;

    run.cancel().await;

    run.cancelled().await;

    let missing = RunId::generate();

    for (id, expected) in [
      (run.id, format!("run `{}` is not running", run.id)),
      (missing, format!("run `{missing}` not found")),
    ] {
      assert_eq!(
        orchestrator.cancel(id).await.unwrap_err().to_string(),
        expected,
      );
    }

    orchestrator.end_session(run.session()).await.unwrap();
  }

  #[tokio::test]
  async fn compaction() {
    let fixture = Fixture::default();

    let run = fixture.start().await.send("compact").await;

    let run = run.completes().await;

    assert_eq!(
      run.transcript.items(),
      [
        Item::Compaction {
          id: "foo".into(),
          state: CompactionState::Completed {
            reduction: Some(Reduction {
              after: 8_000,
              before: 53_000,
            }),
          },
        },
        Item::Message { text: "bar".into() },
      ],
    );

    assert_eq!(
      fixture.state().context(run.thread),
      Some(ContextWindow {
        size: 200_000,
        used: 8_000,
      }),
    );
  }

  #[tokio::test]
  async fn retrying() {
    let fixture = Fixture::default();

    let thread = fixture.start().await;

    let retry = |state| {
      Item::Retry(Retry {
        attempt: 1,
        limit: Some(3),
        reason: "HTTP 529 (overloaded)".into(),
        state,
      })
    };

    assert_eq!(
      thread.send("retry").await.completes().await.transcript,
      vec![
        retry(RetryState::Recovered),
        Item::Message {
          text: "barbaz".into(),
        },
      ]
      .into(),
    );

    assert_eq!(
      thread
        .send("exhaust")
        .await
        .fails("agent returned error for `session/prompt`: foo")
        .await
        .transcript,
      vec![
        retry(RetryState::Failed),
        Item::Message { text: "bar".into() },
      ]
      .into(),
    );
  }

  #[tokio::test]
  async fn cancel_declines_approvals() {
    let fixture = Fixture::default();

    let run = fixture.start().await.send("ask").await;

    let approval = run.asks().await;

    run.cancel().await;

    run.cancelled().await;

    assert_eq!(
      fixture.state().approvals()[&approval].state,
      ApprovalState::Resolved {
        response: ApprovalResponse::Declined,
      },
    );
  }

  #[tokio::test]
  async fn send_declines_approvals() {
    let fixture = Fixture::default();

    let thread = fixture.start().await;

    let run = thread.send("ask").await;

    let approval = run.asks().await;

    thread.send("foo").await.completes().await;

    run.is(&CANCELLED);

    assert_eq!(
      fixture
        .state()
        .approvals()
        .iter()
        .map(|(id, approval)| (*id, approval.state.clone()))
        .collect::<Vec<(ApprovalId, ApprovalState)>>(),
      [(
        approval,
        ApprovalState::Resolved {
          response: ApprovalResponse::Declined,
        },
      )],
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
          SendMode::Queue,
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

    Checkout::init(&empty);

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

    let thread = fixture.start().await;

    assert_eq!(
      orchestrator
        .start_session(thread.id, &"baz".parse().unwrap())
        .await
        .unwrap_err()
        .to_string(),
      "harness `baz` not found",
    );
  }

  #[tokio::test]
  async fn close_while_ending() {
    let fixture = Fixture::default();

    let thread = fixture.start().await;

    let run = thread.send("baz").await;

    run.completes().await;

    let (ended, ()) = tokio::join!(
      fixture.orchestrator.end_session(run.session()),
      thread.close(),
    );

    ended.unwrap();
  }

  #[tokio::test]
  async fn close_after_turn() {
    let fixture = Fixture::default();

    let thread = fixture.start().await;

    let run = thread.send("wait").await;

    run.starts().await;

    fixture
      .orchestrator
      .close_thread_after_turn(CommandId::generate(), thread.id)
      .unwrap();

    assert_eq!(thread.thread().state, ThreadState::Open(Open::default()));

    run.cancel().await;

    run.cancelled().await;

    fixture
      .wait(|state| state.threads()[&thread.id].state == ThreadState::Closed)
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
      .0
      .harnesses
      .configure(vec![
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
        .0
        .harnesses
        .list()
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
      .0
      .harnesses
      .configure(vec![change("harness.foo.label", Some("Foo"))])
      .unwrap();

    assert_eq!(
      orchestrator.state().borrow().harnesses()[&baz].status,
      ProbeStatus::Ready,
    );

    orchestrator
      .0
      .harnesses
      .configure(vec![
        change("harness.baz.args", Some(r#"["bar"]"#)),
        change("harness.baz.program", Some("bob")),
      ])
      .unwrap();

    assert_eq!(
      orchestrator
        .0
        .harnesses
        .list()
        .into_iter()
        .find(|harness| harness.name == baz)
        .map(|harness| (harness.args, harness.program)),
      Some((vec!["bar".to_owned()], "bob".to_owned())),
    );

    let removed = orchestrator
      .0
      .harnesses
      .get(orchestrator.state().borrow().settings(), &baz)
      .unwrap();

    orchestrator
      .0
      .harnesses
      .configure(vec![change("harness.baz.enabled", Some("false"))])
      .unwrap();

    fixture
      .wait(|state| state.harnesses()[&baz].status == ProbeStatus::Disabled)
      .await;

    orchestrator
      .0
      .harnesses
      .configure(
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

    orchestrator
      .0
      .harnesses
      .checked(&removed, Probe::new(ProbeStatus::Ready));

    assert!(!orchestrator.state().borrow().harnesses().contains_key(&baz));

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
          .0
          .harnesses
          .configure(changes)
          .unwrap_err()
          .to_string(),
        expected,
      );
    }

    let project = ProjectId::generate();

    assert_eq!(
      orchestrator
        .0
        .harnesses
        .configure(vec![Change {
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
  async fn mcp_servers() {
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

    let configure = |changes: Vec<Change>| {
      fixture
        .orchestrator
        .execute(None, Command::ConfigureSettings { changes })
    };

    configure(vec![
      change("mcp.foo.command", Some("bar")),
      change("mcp.foo.args", Some(r#"["baz"]"#)),
      change("mcp.foo.env.QUX", Some("quux")),
      change("mcp.foo.secret.BOB", Some("corge")),
      change("mcp.bar.url", Some("https://bar")),
      change("mcp.bar.header.Baz", Some("grault")),
      change("mcp.baz.command", Some("baz")),
      change("mcp.baz.enabled", Some("false")),
    ])
    .await
    .unwrap();

    let secrets = fixture.data.join("secrets.json");

    assert_eq!(
      std::fs::read_to_string(&secrets).unwrap(),
      indoc! {r#"
        {
          "mcp.foo.env": {
            "BOB": "corge"
          },
          "mcp.bar.header": {
            "Baz": "grault"
          }
        }"#},
    );

    let database =
      std::fs::read(fixture.data.join(Orchestrator::DATABASE)).unwrap();

    for secret in [b"corge".as_slice(), b"grault"] {
      assert!(
        !database
          .windows(secret.len())
          .any(|window| window == secret),
      );
    }

    fixture
      .start()
      .await
      .send("servers")
      .await
      .says(
        r#"[{"type":"http","name":"bar","url":"https://bar","headers":[{"name":"Baz","value":"grault"}]},{"name":"foo","command":"bar","args":["baz"],"env":[{"name":"BOB","value":"corge"},{"name":"QUX","value":"quux"}]}]"#,
      )
      .await;

    configure(
      ["mcp.foo.secret.BOB", "mcp.bar.header.Baz"]
        .map(|key| change(key, None))
        .to_vec(),
    )
    .await
    .unwrap();

    assert_eq!(std::fs::read_to_string(&secrets).unwrap(), "{}");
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
              program: Fake::PROGRAM.into(),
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

    let project = fixture.project().await;

    assert_eq!(fixture.project().await, project);

    let thread = orchestrator
      .create_thread(
        CommandId::generate(),
        project,
        "foo",
        Placement::Worktree { base: None },
      )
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
      [1, 2, 3],
    );

    assert_eq!(orchestrator.subscribe(3).unwrap().records, []);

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
        sequence: 4,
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

    let (cleanup, forgotten, queued) = (
      CleanupId::generate(),
      ThreadId::generate(),
      RunId::generate(),
    );

    let mut store = Store::open(&data.join("mikage.redb")).unwrap();

    for event in [
      Event::ProjectCreated {
        id: project,
        name: "foo".into(),
        root: "/foo".into(),
      },
      Event::ThreadCreated {
        id: forgotten,
        parent: None,
        pending: true,
        project,
        title: "foo".into(),
        worktree: "/bar".into(),
      },
      Event::RunQueued {
        attachments: Vec::new(),
        fresh: false,
        id: queued,
        origin: Origin::default(),
        prompt: "foo".into(),
        steer: false,
        thread: forgotten,
      },
      Event::ThreadCreated {
        id: thread,
        parent: None,
        pending: false,
        project,
        title: "bar".into(),
        worktree: "/baz".into(),
      },
      Event::WorktreeCommitting {
        message: None,
        publish: Publish::Commit,
        thread,
      },
      Event::CleanupStarted {
        entries: Vec::new(),
        id: cleanup,
        threads: vec![thread],
      },
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: "foo".parse().unwrap(),
        id: session,
        native: None,
        since: None,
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

    let state =
      Orchestrator::open(data, Fake::acp(), Vec::new(), Timing::default())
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

    let message = "server restarted".to_owned();

    assert_eq!(
      state.threads()[&forgotten].worktree_state,
      WorktreeState::Failed {
        message: message.clone(),
      },
    );

    assert_eq!(
      state.runs()[&queued].state,
      RunState::Failed {
        message: message.clone(),
      },
    );

    assert_eq!(
      state.threads()[&thread].commit,
      Some(CommitState::Failed {
        message: message.clone(),
      }),
    );

    assert_eq!(
      state.cleanup(),
      Some(&Cleanup {
        entries: vec![CleanupEntry {
          outcome: CleanupOutcome::Failed { message },
          path: "/baz".into(),
          thread,
        }],
        id: cleanup,
        pending: BTreeSet::new(),
      }),
    );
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

    fixture
      .start()
      .await
      .send("bar")
      .await
      .fails("effect panicked")
      .await;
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
              request: WorktreeRequest::default(),
              thread,
            },
            Effect::StartTurn {
              harness: "foo".parse().unwrap(),
              run: next,
              thread: restored,
            },
          ]
          .iter()
          .map(|effect| effect.enqueue(CommandId::generate()))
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
              fresh: false,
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
              fresh: false,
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

    let repository = Checkout::new(&fixture.repository);

    committed(&repository);

    repository.git(&["worktree", "add", "--no-checkout", worktree.as_str()]);

    repository.git(&[
      "worktree",
      "lock",
      "--reason=initializing",
      worktree.as_str(),
    ]);

    let orchestrator =
      Orchestrator::open(data, Fake::acp(), Vec::new(), Timing::default())
        .unwrap();

    orchestrator.serve(None);

    let state = tokio::time::timeout(
      Duration::from_secs(5),
      orchestrator.state().wait_for(|state| {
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
    let (started, starts) = oneshot::channel();

    let started = Mutex::new(Some(started));

    let spawner = Spawner::new(move |command, stderr| {
      let Some(started) = started.lock().unwrap().take() else {
        return Fake::spawn(command, stderr);
      };

      Ok(Process::memory(stderr, |stdin, stdout, _| async move {
        let _pipes = (stdin, stdout);
        started.send(()).unwrap();
        std::future::pending().await
      }))
    });

    let fixture = Fixture::open(
      Acp::new(spawner),
      vec![Fixture::harness("foo", &[])],
      Timing::default(),
    );

    let thread = fixture.start().await;

    let first = thread.send("baz").await;

    starts.await.unwrap();

    first.cancel().await;

    thread.send("baz").await.completes().await;

    first.is(&RunState::Cancelled);
  }

  #[tokio::test]
  async fn base() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let repository = Checkout::new(&fixture.repository);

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
      repository.git(&["checkout", "-q", "-b", branch]);
      repository.write("mikage.toml", setup).commit(branch);
      repository.git(&["checkout", "-q", "-"]);
    }

    repository.write("garply/fred", "thud");

    let project = fixture.project().await;

    let create = async |base: Option<&str>| {
      let base = base.map(str::to_owned);

      orchestrator
        .create_thread(
          CommandId::generate(),
          project,
          "qux",
          Placement::Worktree { base },
        )
        .await
        .map(|thread| fixture.handle(thread))
    };

    assert_eq!(
      create(Some("quux")).await.err().unwrap().to_string(),
      "no branch or commit named `quux`",
    );

    let thread = create(Some("foo")).await.unwrap();

    let checkout = thread.checkout().await;

    assert_eq!(
      thread.thread().base,
      Some(repository.git(&["rev-parse", "foo"])),
    );

    assert_eq!(checkout.read("bar"), format!("{}\n", repository.path()));

    assert_eq!(
      checkout.read("plugh"),
      if cfg!(target_os = "macos") {
        "thud"
      } else {
        ""
      },
    );

    create(Some("baz"))
      .await
      .unwrap()
      .becomes(WorktreeState::Failed {
        message: "setup command `exit 3` failed with exit status: 3\n".into(),
      })
      .await;

    let thread = create(Some("corge")).await.unwrap();

    thread
      .becomes(WorktreeState::Failed {
        message: formatdoc! {"
          failed to parse `{}/mikage.toml`: TOML parse error at line 1, column 1
            |
          1 | grault = 1
            | ^^^^^^
          unknown field `grault`, expected `clone` or `setup`
        ", thread.thread().worktree},
      })
      .await;

    let checkout = create(None).await.unwrap().checkout().await;

    assert!(!checkout.path().join("mikage.toml").exists());
  }

  #[tokio::test]
  async fn branch_names() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let repository = Checkout::new(&fixture.repository);

    for branch in ["mikage/baz", "mikage/Qux/foo"] {
      repository.git(&["branch", branch]);
    }

    let project = fixture.project().await;

    let branch = async |thread: ThreadHandle<'_>| {
      let branch = thread.checkout().await.git(&["branch", "--show-current"]);

      assert_eq!(thread.thread().branch.as_deref(), Some(branch.as_str()));

      branch
    };

    let (first, second) = tokio::join!(
      fixture.create(project, "Foo bar"),
      fixture.create(project, "Foo bar"),
    );

    let mut branches = [branch(first).await, branch(second).await];

    branches.sort();

    assert_eq!(branches, ["mikage/foo-bar", "mikage/foo-bar-2"]);

    let case = async |title: &str, expected: &str| {
      assert_eq!(branch(fixture.create(project, title).await).await, expected);
    };

    case("baz", "mikage/baz-2").await;

    case("qux", "mikage/qux-2").await;

    let Response::Branches { mut branches, .. } = orchestrator
      .execute(
        None,
        Command::Branches {
          project,
          thread: None,
        },
      )
      .await
      .unwrap()
    else {
      panic!("no branches");
    };

    branches.sort();

    assert_eq!(
      branches,
      [
        repository.git(&["branch", "--show-current"]),
        "mikage/Qux/foo".into(),
        "mikage/baz".into(),
      ],
    );

    repository.git(&["update-ref", "refs/remotes/foo/mikage/garply", "HEAD"]);

    case("garply", "mikage/garply-2").await;

    orchestrator
      .execute(
        None,
        Command::ConfigureSettings {
          changes: vec![Change {
            key: SettingKey::BranchPrefix,
            scope: Scope::Project(project),
            value: Some("".into()),
          }],
        },
      )
      .await
      .unwrap();

    case("Corge", "corge").await;

    let thread = fixture.create(project, "搜索").await;

    let id = thread.id.to_string();

    assert_eq!(branch(thread).await, id[id.len() - 8..]);

    let named = first.thread().branch;

    orchestrator
      .execute(
        None,
        Command::RenameThread {
          thread: first.id,
          title: "grault".into(),
        },
      )
      .await
      .unwrap();

    first.close().await;

    orchestrator
      .reopen_thread(CommandId::generate(), first.id)
      .unwrap();

    assert_eq!(first.becomes(WorktreeState::Ready).await.branch, named);
  }

  #[tokio::test]
  async fn fetch_timeout() {
    let fixture = Fixture::new(Timing {
      fetch: Duration::from_millis(100),
      ..Timing::default()
    });

    let repository = Checkout::new(&fixture.repository);

    repository.git(&["remote", "add", "origin", "ssh://foo/bar"]);

    for (key, value) in [
      ("ssh.variant", "simple"),
      (
        "core.sshCommand",
        "while kill -0 $PPID 2>/dev/null; do sleep 0.1; done; :",
      ),
    ] {
      repository.git(&["config", key, value]);
    }

    assert_eq!(
      fixture
        .start()
        .await
        .checkout()
        .await
        .git(&["rev-parse", "HEAD"]),
      repository.git(&["rev-parse", "HEAD"]),
    );
  }

  #[tokio::test]
  async fn start_from_remote() {
    let fixture = Fixture::default();

    let repository = Checkout::new(&fixture.repository);

    let remote = Checkout::new(&fixture.repository.with_file_name("remote"));

    repository.git(&["init", "-q", "--bare", remote.path().as_str()]);

    repository.git(&["remote", "add", "origin", remote.path().as_str()]);

    remote.write(
      "objects/info/alternates",
      &format!("{}/.git/objects\n", repository.path()),
    );

    let head = |branch: &str| repository.git(&["rev-parse", branch]);

    let push = |branch: &str| {
      let commit = repository.git(&[
        "commit-tree",
        "-p",
        "HEAD",
        "-m",
        branch,
        "HEAD^{tree}",
      ]);

      remote.git(&["update-ref", &format!("refs/heads/{branch}"), &commit]);

      commit
    };

    for branch in ["foo", "baz", "qux"] {
      repository.git(&["branch", branch]);
    }

    let current = repository.git(&["branch", "--show-current"]);

    let [ahead, renamed, diverged] = [&current, "bar", "baz"].map(push);

    repository.git(&["config", "branch.foo.remote", "origin"]);

    repository.git(&["config", "branch.foo.merge", "refs/heads/bar"]);

    repository.git(&["checkout", "-q", "baz"]);

    repository.commit("corge");

    repository.git(&["checkout", "-q", "-"]);

    let local = head("baz");

    let project = fixture.project().await;

    let case = async |base: Option<&str>, expected: &str, fetched: bool| {
      let thread = fixture
        .create_in(
          project,
          "foo",
          Placement::Worktree {
            base: base.map(str::to_owned),
          },
        )
        .await;

      let checkout = thread.checkout().await;

      let thread = thread.thread();

      assert_eq!(
        (
          checkout.git(&["rev-parse", "HEAD"]),
          thread.base,
          thread.setup.stages[0].kind == StageKind::Fetch,
        ),
        (expected.to_owned(), Some(expected.to_owned()), fetched),
        "{base:?}",
      );
    };

    case(None, &ahead, true).await;

    case(Some("foo"), &renamed, true).await;

    case(Some("baz"), &diverged, true).await;

    assert_eq!(head("baz"), local);

    case(Some("qux"), &head("qux"), true).await;

    case(Some("origin/bar"), &renamed, true).await;

    repository.git(&["remote", "set-url", "origin", "/foo"]);

    case(Some("foo"), &head("foo"), true).await;

    repository.git(&["remote", "set-url", "origin", remote.path().as_str()]);

    fixture
      .orchestrator
      .execute(
        None,
        Command::ConfigureSettings {
          changes: vec![Change {
            key: SettingKey::StartFromRemote,
            scope: Scope::Project(project),
            value: Some(SettingValue::Bool(false)),
          }],
        },
      )
      .await
      .unwrap();

    case(Some("foo"), &head("foo"), false).await;
  }

  #[tokio::test]
  async fn clone_project() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let root = fixture.data.join("foo");

    let url = format!("file://{}", fixture.repository)
      .parse::<CloneUrl>()
      .unwrap();

    let start = |root: &Utf8Path, url: &CloneUrl| {
      orchestrator.execute(
        None,
        Command::CloneProject {
          root: root.into(),
          url: url.clone(),
        },
      )
    };

    assert_eq!(
      start(&root, &url).await.unwrap_err().to_string(),
      format!(
        "`{url}` cannot be cloned: only https, ssh and git URLs are allowed"
      ),
    );

    orchestrator.allow_local_clones();

    start(&root, &url).await.unwrap();

    let state = fixture.wait(|state| state.clones().is_empty()).await;

    assert_eq!(
      state.projects().values().cloned().collect::<Vec<Project>>(),
      [Project {
        name: "foo".into(),
        root: root.clone(),
        scratch: false,
      }],
    );

    assert_eq!(
      start(&root, &url).await.unwrap_err().to_string(),
      format!("`{root}` already exists and is not empty"),
    );

    let missing = fixture.data.join("bar");

    let Response::CloneStarted { clone } = start(
      &fixture.data.join("baz"),
      &format!("file://{missing}").parse().unwrap(),
    )
    .await
    .unwrap() else {
      panic!("the clone did not start");
    };

    let state = fixture
      .wait(|state| !state.clones()[&clone].cloning())
      .await;

    assert_eq!(
      state.clones()[&clone].state,
      CloneState::Failed {
        message: formatdoc! {"
          fatal: '{missing}' does not appear to be a git repository
          fatal: Could not read from remote repository.
          Please make sure you have the correct access rights
          and the repository exists."
        },
      },
    );

    orchestrator.cancel_clone(clone).unwrap();

    assert_eq!(
      orchestrator.cancel_clone(clone).unwrap_err().to_string(),
      format!("clone `{clone}` not found"),
    );
  }

  #[tokio::test]
  async fn create_project() {
    #[track_caller]
    fn case(result: Result<ProjectId>, expected: &str) {
      assert_eq!(result.unwrap_err().to_string(), expected);
    }

    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let root = fixture.data.join("foo");

    let project = orchestrator.create_project(&root).await.unwrap();

    assert_eq!(
      fixture.state().projects()[&project],
      Project {
        name: "foo".into(),
        root: root.clone(),
        scratch: false,
      },
    );

    fixture.create(project, "bar").await.checkout().await;

    case(
      orchestrator.create_project(&root).await,
      &format!("`{root}` already exists and is not empty"),
    );

    case(
      orchestrator.create_project("foo".into()).await,
      "`foo` is not an absolute path",
    );
  }

  #[tokio::test]
  async fn scratch() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = orchestrator.open_scratch().await.unwrap();

    assert_eq!(orchestrator.open_scratch().await.unwrap(), project);

    assert_eq!(
      fixture.state().projects()[&project],
      Project {
        name: "No project".into(),
        root: fixture.data.join("scratch"),
        scratch: true,
      },
    );

    fixture.create(project, "foo").await.checkout().await;
  }

  #[tokio::test]
  async fn receipts() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = fixture.project().await;

    let id = CommandId::generate();

    let thread = orchestrator
      .create_thread(id, project, "foo", Placement::Worktree { base: None })
      .await
      .unwrap();

    assert_eq!(
      orchestrator
        .execute(
          Some(id),
          Command::CreateThread {
            placement: Placement::Worktree { base: None },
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
          mode: SendMode::Queue,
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
          placement: Placement::Worktree {
            base: Some("HEAD".into()),
          },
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

    let thread = fixture.start().await;

    let worktree = thread.thread().worktree;

    assert_eq!(
      worktree,
      orchestrator
        .0
        .data
        .join("worktrees")
        .join(thread.id.to_string()),
    );

    let session = orchestrator
      .start_session(thread.id, &"foo".parse().unwrap())
      .await
      .unwrap();

    assert!(worktree.join(".git").exists());

    let mut notices = orchestrator.subscribe(0).unwrap().notices;

    let run = fixture.run(fixture.prompt(session, "ask"));

    let approval = run.asks().await;

    let transcript =
      Transcript::from(vec![Item::Message { text: "ask".into() }]);

    assert_eq!(
      orchestrator.subscribe(0).unwrap().tails,
      [Tail {
        run: run.id,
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
        run: run.id,
        session,
      },
    );

    assert_eq!(run.completes().await.transcript, transcript);

    assert_eq!(orchestrator.subscribe(0).unwrap().tails, []);

    fixture
      .wait(|state| state.suggestion(thread.id) == Some((run.id, "baz")))
      .await;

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

    thread.close().await;

    fixture.wait(|_| !worktree.exists()).await;

    let state = fixture.state();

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
        run: Some(run.id),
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
      run.run(),
      Run {
        attachments: Vec::new(),
        changes: Vec::new(),
        checkpoint: None,
        end: None,
        ended: run.run().ended,
        fresh: false,
        origin: Origin::User,
        prompt: "ask".into(),
        rewound: false,
        session: Some(session),
        state: RunState::Completed {
          stop_reason: StopReason::EndTurn,
        },
        steer: false,
        suggestion: Some("baz".into()),
        summaries: BTreeMap::new(),
        thread: thread.id,
        transcript,
      },
    );

    assert_eq!(state.sessions()[&session].state, SessionState::Ended);

    assert_eq!(
      state.sessions()[&session].capabilities,
      [Capability::Configure, Capability::McpHttp]
        .into_iter()
        .collect(),
    );

    assert_eq!(thread.thread().state, ThreadState::Closed);
  }

  fn held(gate: &Arc<tokio::sync::Mutex<()>>) -> Fixture {
    let gate = gate.clone();

    let spawner = Spawner::new(move |command, stderr| {
      Ok(Fake::spawn(command, stderr)?.held(gate.clone()))
    });

    Fixture::open(
      Acp::new(spawner),
      vec![Fixture::harness("foo", &[])],
      Timing::default(),
    )
  }

  #[tokio::test]
  async fn send_while_ending() {
    let gate = Arc::new(tokio::sync::Mutex::new(()));

    let fixture = held(&gate);

    let thread = fixture.start().await;

    let other = fixture.create(fixture.project().await, "bar").await;

    let run = thread.send("baz").await;

    run.completes().await;

    let held = gate.lock().await;

    let (ended, sent) =
      tokio::join!(fixture.orchestrator.end_session(run.session()), async {
        let sent = thread.send("foo").await;

        other.send("bar").await.completes().await;

        sent.is(&RunState::Queued);

        drop(held);

        sent
      },);

    ended.unwrap();

    sent.completes().await;
  }

  #[tokio::test]
  async fn settle_inactive() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let run = thread.send("foo").await;

    run.completes().await;

    let checkout = thread.checkout().await;

    std::fs::write(fixture.repository.join(".git/info/exclude"), "ignored")
      .unwrap();

    checkout.write("ignored", "bar");

    let now = Timestamp::now() + Duration::from_hours(8 * 24);

    orchestrator.settle_inactive(now).await;

    assert!(thread.thread().is_open());

    orchestrator.view_thread(run.id, thread.id).unwrap();

    orchestrator.settle_inactive(now).await;

    assert_eq!(thread.thread().state, ThreadState::Closed);

    assert_eq!(
      fixture.state().sessions()[&run.session()].state,
      SessionState::Ended,
    );

    let run = thread.send("baz").await;

    run.completes().await;

    orchestrator.view_thread(run.id, thread.id).unwrap();

    assert!(checkout.path().join("ignored").exists());

    orchestrator.settle_inactive(now).await;

    assert_eq!(thread.thread().state, ThreadState::Closed);

    orchestrator
      .reopen_thread(CommandId::generate(), thread.id)
      .unwrap();

    thread.checkout().await;

    orchestrator.settle_inactive(now).await;

    assert!(thread.thread().is_open());
  }

  #[tokio::test]
  async fn resume_while_settling() {
    let gate = Arc::new(tokio::sync::Mutex::new(()));

    let fixture = held(&gate);

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let run = thread.send("limit 2100-01-01T00:00:00Z").await;

    let at = "2100-01-01T00:00:00Z".parse::<Timestamp>().unwrap();

    run.limits("foo", Some(at)).await;

    orchestrator.view_thread(run.id, thread.id).unwrap();

    let held = gate.lock().await;

    tokio::join!(
      orchestrator
        .settle_inactive(Timestamp::now() + Duration::from_hours(8 * 24)),
      async {
        orchestrator
          .resume_limited(CommandId::generate(), thread.id, ResumeWhen::AtReset)
          .unwrap();

        drop(held);
      },
    );

    assert_eq!(thread.thread().queue(), QueueState::Resuming { at });
  }

  #[tokio::test]
  async fn send_while_settling() {
    let gate = Arc::new(tokio::sync::Mutex::new(()));

    let fixture = held(&gate);

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let run = thread.send("foo").await;

    run.completes().await;

    orchestrator.view_thread(run.id, thread.id).unwrap();

    let held = gate.lock().await;

    let ((), sent) = tokio::join!(
      orchestrator
        .settle_inactive(Timestamp::now() + Duration::from_hours(8 * 24)),
      async {
        let sent = thread.send("bar").await;

        drop(held);

        sent
      },
    );

    sent.completes().await;

    assert!(thread.thread().is_open());
  }

  #[tokio::test]
  async fn session_over() {
    let fixture = Fixture::default();

    let run = fixture.start().await.send("ask").await;

    run.asks().await;

    fixture.orchestrator.session_over(run.session()).unwrap();

    run.is(&RunState::Failed {
      message: "session ended".into(),
    });

    let state = fixture.state();

    assert_eq!(state.pending_approvals().count(), 0);

    assert_eq!(state.sessions()[&run.session()].state, SessionState::Ended);
  }

  #[tokio::test]
  async fn settle_keeps_uncommitted_worktree() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let checkout = thread.checkout().await;

    checkout.write("foo", "bar");

    let foo = checkout.path().join("foo");

    closed(orchestrator, thread.id);

    let effect = Effect::RemoveWorktree { thread: thread.id };

    orchestrator.effect(&effect).await.unwrap();

    assert_eq!(std::fs::read_to_string(&foo).unwrap(), "bar");

    std::fs::remove_file(foo).unwrap();

    orchestrator.effect(&effect).await.unwrap();

    assert!(!checkout.path().exists());
  }

  #[tokio::test]
  async fn reopen() {
    let fixture = Fixture::default();

    let thread = fixture.start().await;

    let checkout = thread.checkout().await;

    thread.close().await;

    thread.send("bar").await.completes().await;

    let Thread {
      state,
      worktree_state,
      ..
    } = thread.thread();

    assert_eq!(
      (state, worktree_state),
      (ThreadState::Open(Open::default()), WorktreeState::Ready),
    );

    assert_eq!(checkout.git(&["branch", "--show-current"]), "mikage/foo",);
  }

  #[tokio::test]
  async fn reopen_thread() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let checkout = thread.checkout().await;

    let base = thread.thread().base;

    let reopen =
      || orchestrator.reopen_thread(CommandId::generate(), thread.id);

    assert_eq!(
      reopen().unwrap_err().to_string(),
      format!("thread `{}` is open", thread.id),
    );

    checkout.git(&["switch", "-q", "-c", "bar"]);

    checkout.write("foo", "bar").commit("foo");

    checkout.git(&["remote", "add", "origin", "/foo"]);

    orchestrator
      .0
      .worktrees
      .diff(thread.id, &DiffOptions::default())
      .await
      .unwrap();

    thread.close().await;

    fixture.wait(|_| !checkout.path().exists()).await;

    reopen().unwrap();

    let reopened = thread.becomes(WorktreeState::Ready).await;

    assert!(reopened.is_open());

    assert_eq!(
      (reopened.base, reopened.branch, reopened.remote),
      (base, Some("bar".into()), Some("origin".into())),
    );

    assert_eq!(checkout.read("foo"), "bar");
  }

  #[tokio::test]
  async fn reopen_unadded() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let repository = Checkout::new(&fixture.repository);

    let thread = fixture.start().await;

    let run = thread.send("tool").await.completes().await;

    repository.git(&["checkout", "-q", "-b", "baz"]);

    repository.commit("baz");

    repository.git(&["checkout", "-q", "-"]);

    let project = thread.thread().project;

    let reopened = async |forked: bool| {
      let paused = orchestrator
        .0
        .worktrees
        .pause_changes(&thread.thread().worktree)
        .await;

      let command = CommandId::generate();

      let id = if forked {
        orchestrator.fork_thread(command, thread.id, None).await
      } else {
        let base = Some("baz".into());

        orchestrator
          .create_thread(command, project, "qux", Placement::Worktree { base })
          .await
      }
      .unwrap();

      orchestrator
        .execute(None, Command::CancelWorktree { thread: id })
        .await
        .unwrap();

      drop(paused);

      drained(&fixture).await;

      let unadded = fixture.handle(id);

      unadded.close().await;

      orchestrator
        .reopen_thread(CommandId::generate(), id)
        .unwrap();

      unadded
    };

    assert_eq!(
      reopened(false)
        .await
        .checkout()
        .await
        .git(&["rev-parse", "HEAD"]),
      repository.git(&["rev-parse", "baz"]),
    );

    let fork = reopened(true).await;

    let checkout = fork.checkout().await;

    assert_eq!(checkout.read("foo"), "bar\n");

    checkout.write("foo", "qux");

    let request = WorktreeRequest {
      checkpoint: run.end,
      ..WorktreeRequest::default()
    };

    orchestrator
      .0
      .worktrees
      .prepare(fork.id, &fork.thread(), &request)
      .await
      .unwrap();

    assert_eq!(checkout.read("foo"), "qux");
  }

  #[tokio::test]
  async fn reopen_shared() {
    let fixture = Fixture::default();

    let parent = fixture.start().await;

    parent.send("foo").await;

    let (_, child, _) = parent.delegate("foo").await.unwrap();

    for thread in [parent, child] {
      thread.close().await;
    }

    let worktree = child.thread().worktree;

    fixture.wait(|_| !worktree.exists()).await;

    fixture
      .orchestrator
      .reopen_thread(CommandId::generate(), child.id)
      .unwrap();

    assert_eq!(
      child.becomes(WorktreeState::Ready).await.branch,
      parent.thread().branch,
    );
  }

  #[tokio::test]
  async fn settle_cancels_queue() {
    let fixture = Fixture::default();

    let thread = fixture.start().await;

    let first = thread.send("wait").await;

    let second = thread.send("bar").await;

    first.says("wait").await;

    thread.close().await;

    first.is(&CANCELLED);

    second.is(&RunState::Cancelled);

    assert_eq!(thread.thread().state, ThreadState::Closed);
  }

  #[tokio::test]
  async fn delete_thread() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let checkout = thread.checkout().await;

    let run = thread.send("wait").await;

    run.starts().await;

    assert_eq!(
      orchestrator
        .delete_thread(CommandId::generate(), thread.id)
        .await
        .unwrap_err()
        .to_string(),
      format!("thread `{}` has a running run", thread.id),
    );

    run.cancel().await;

    run.cancelled().await;

    thread.send("foo").await;

    orchestrator
      .log()
      .append(Event::QueuePaused { thread: thread.id })
      .unwrap();

    let shared = ThreadId::generate();

    orchestrator
      .log()
      .append(Event::ThreadCreated {
        id: shared,
        parent: None,
        pending: false,
        project: thread.thread().project,
        title: "bar".into(),
        worktree: checkout.path().into(),
      })
      .unwrap();

    let kept = orchestrator
      .start_session(shared, &"foo".parse().unwrap())
      .await
      .unwrap();

    let command = CommandId::generate();

    orchestrator
      .delete_thread(command, thread.id)
      .await
      .unwrap();

    let state = fixture.state();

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

    assert_eq!(
      orchestrator.log().store().attempts(command).unwrap().len(),
      1,
    );
  }

  #[tokio::test]
  async fn delete_worktree() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let checkout = thread.checkout().await;

    checkout.write("foo", "bar");

    let worktree = checkout.path();

    let effect = Effect::DeleteWorktree {
      root: fixture.repository.clone(),
      thread: thread.id,
      worktree: worktree.into(),
    };

    orchestrator.effect(&effect).await.unwrap();

    assert!(worktree.join("foo").exists());

    std::fs::remove_file(worktree.join("foo")).unwrap();

    checkout.git(&["switch", "--quiet", "--detach"]);

    checkout.write("bar", "").commit("foo");

    orchestrator.effect(&effect).await.unwrap();

    assert!(worktree.exists());

    checkout.git(&["switch", "--quiet", "-c", "foo"]);

    let project = thread.thread().project;

    orchestrator
      .log()
      .append(Event::ThreadDeleted { id: thread.id })
      .unwrap();

    assert_eq!(
      orchestrator
        .effect(&Effect::RemoveWorktree { thread: thread.id })
        .await
        .unwrap(),
      Vec::new(),
    );

    assert!(worktree.exists());

    let shared = ThreadId::generate();

    orchestrator
      .log()
      .append(Event::ThreadCreated {
        id: shared,
        parent: None,
        pending: false,
        project,
        title: "bar".into(),
        worktree: worktree.into(),
      })
      .unwrap();

    orchestrator.effect(&effect).await.unwrap();

    assert!(worktree.exists());

    orchestrator
      .log()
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
        .log()
        .append(Event::SettingChanged {
          key: key.clone(),
          scope: Scope::Global,
          value: Some(key.value(value)),
        })
        .unwrap();
    }

    let id = fixture
      .orchestrator
      .0
      .worktrees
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

    let repository = Checkout::new(&fixture.repository);

    let [clean, edited] =
      [ThreadId::generate(), ThreadId::generate()].map(|thread| {
        let path = fixture.data.join("worktrees").join(thread.to_string());

        repository.git(&[
          "worktree",
          "add",
          "--quiet",
          "-b",
          &format!("mikage/{thread}"),
          path.as_str(),
        ]);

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

    repository.git(&["rev-parse", "--verify", &format!("mikage/{}", clean.0)]);
  }

  type CleanupCase<'a> = (
    &'a [(SettingKey, &'a str)],
    &'a dyn Fn(ThreadId, &Checkout),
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

    let repository = Checkout::new(&fixture.repository);

    started(orchestrator, fixture.create(project, "foo").await.id);

    for (index, (settings, prepare, outcome, worktree, branch)) in
      cases.iter().enumerate()
    {
      let thread = fixture.create(project, "foo").await;

      let checkout = thread.checkout().await;

      let named = thread.thread().branch.unwrap();

      let thread = thread.id;

      prepare(thread, &checkout);

      let cleanup = cleaned(fixture, settings).await;

      let branches = repository.git(&["branch", "--list", &named]);

      let path = checkout.path();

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
          !branches.is_empty(),
        ),
        (*outcome, *worktree, *branch),
        "case {index}",
      );

      if path.exists() {
        repository.git(&["worktree", "remove", "--force", path.as_str()]);
      }

      let sessions = fixture
        .state()
        .live_sessions(thread)
        .map(|(id, _)| id)
        .collect::<Vec<SessionId>>();

      for id in sessions {
        orchestrator
          .log()
          .append(Event::SessionEnded { id })
          .unwrap();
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

    Checkout::new(&fixture.repository)
      .write(".git/info/exclude", "foo\nnode_modules\n");

    let project = fixture.project().await;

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
            worktree.write("qux", "baz");
            closed(orchestrator, thread);
          },
          Some("has local changes"),
          true,
          true,
        ),
        (
          &[(SettingKey::Keep, "tracked")],
          &|thread, worktree| {
            worktree.write("qux", "baz");
            closed(orchestrator, thread);
          },
          Some("removed"),
          false,
          false,
        ),
      ],
    )
    .await;
  }

  #[tokio::test]
  async fn cleanup_keeps_any() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    Checkout::new(&fixture.repository)
      .write(".git/info/exclude", "foo\nnode_modules\n");

    let project = fixture.project().await;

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
          &|thread, worktree| {
            worktree.write("foo", "bar");
            closed(orchestrator, thread);
          },
          Some("has local changes"),
          true,
          true,
        ),
        (
          &[],
          &|thread, worktree| {
            worktree.write("node_modules/foo", "bar");
            closed(orchestrator, thread);
          },
          Some("removed"),
          false,
          false,
        ),
        (
          &[],
          &|thread, worktree| {
            worktree.git(&["switch", "--quiet", "--detach"]);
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

    let project = fixture.project().await;

    let thread = fixture.create(project, "foo").await;

    let automation = orchestrator
      .create_automation(
        CommandId::generate(),
        spec(project, every(1)),
        Some(thread.id),
      )
      .unwrap();

    let checkout = thread.checkout().await;

    let worktree = checkout.path();

    orchestrator.archive_thread(thread.id, true).unwrap();

    cleaned(&fixture, &[(SettingKey::DeleteUnchanged, "true")]).await;

    assert!(!worktree.exists());

    let (_, run) = orchestrator
      .run_automation(CommandId::generate(), automation)
      .unwrap();

    let run = fixture.run(run);

    assert!(run.completes().await.checkpoint.is_some());

    assert_eq!(thread.thread().worktree_state, WorktreeState::Ready);

    assert!(worktree.exists());

    orchestrator.end_session(run.session()).await.unwrap();

    cleaned(&fixture, &[]).await;

    assert!(!worktree.exists());

    let cleanup = CleanupId::generate();

    assert_eq!(
      orchestrator
        .effect(&Effect::CleanWorktree {
          cleanup,
          path: worktree.into(),
          thread: thread.id,
        })
        .await
        .unwrap(),
      [Event::WorktreeCleaned {
        cleanup,
        entry: CleanupEntry {
          outcome: CleanupOutcome::Removed { bytes: 0 },
          path: worktree.into(),
          thread: thread.id,
        },
      }],
    );

    orchestrator.archive_thread(thread.id, false).unwrap();

    orchestrator
      .rewind(CommandId::generate(), run.id, true)
      .await
      .unwrap();

    assert_eq!(thread.thread().worktree_state, WorktreeState::Ready,);

    assert!(worktree.exists());
  }

  #[tokio::test]
  async fn cleanup_merged() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let repository = Checkout::new(&fixture.repository);

    let project = fixture.project().await;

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
          &|_, worktree| {
            committed(worktree);

            repository.git(&[
              "merge",
              "--quiet",
              "--ff-only",
              &worktree.git(&["branch", "--show-current"]),
            ]);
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
      ],
    )
    .await;
  }

  #[tokio::test]
  async fn cleanup_unchanged() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let repository = Checkout::new(&fixture.repository);

    let project = fixture.project().await;

    cleanup_cases(
      &fixture,
      project,
      &[
        (
          &[
            (SettingKey::DeleteMerged, "false"),
            (SettingKey::DeleteUnchanged, "true"),
          ],
          &|thread, _| {
            orchestrator
              .log()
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
            worktree.git(&["switch", "--quiet", "-c", "foo"]);

            orchestrator
              .log()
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

    repository.git(&["rev-parse", "--verify", "foo"]);
  }

  #[tokio::test]
  async fn cleanup_skips() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let repository = Checkout::new(&fixture.repository);

    let project = fixture.project().await;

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
            orchestrator
              .log()
              .append(Event::QueuePaused { thread })
              .unwrap();
            orchestrator
              .log()
              .append(Event::RunQueued {
                attachments: Vec::new(),
                fresh: false,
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
              .log()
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
            let named = worktree.git(&["branch", "--show-current"]);

            worktree.git(&[
              "switch",
              "--quiet",
              "-c",
              &format!("foo/{thread}"),
            ]);
            repository.git(&["branch", "--quiet", "-D", &named]);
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
              .log()
              .append(Event::ThreadCreated {
                id: ThreadId::generate(),
                parent: None,
                pending: false,
                project,
                title: "foo".into(),
                worktree: worktree.path().into(),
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
      .log()
      .append(Event::ThreadClosed { id: thread })
      .unwrap();
  }

  fn committed(checkout: &Checkout) {
    checkout
      .write("bar", checkout.path().as_str())
      .commit("foo");
  }

  fn started(orchestrator: &Orchestrator, thread: ThreadId) {
    orchestrator
      .log()
      .append(Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: "foo".parse().unwrap(),
        id: SessionId::generate(),
        native: None,
        since: None,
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

    let project = fixture.project().await;

    let recent = ThreadId::generate_at(
      ThreadId::generate().unix_ms().unwrap().unsigned_abs() - 30 * 3_600_000,
    );

    let [thread, recent] = [ThreadId::generate_at(0), recent].map(|thread| {
      let effect = Effect::AddWorktree {
        request: WorktreeRequest::default(),
        thread,
      };

      let commit = Commit::new()
        .effect(effect.enqueue(CommandId::generate()))
        .event(Event::ThreadCreated {
          id: thread,
          parent: None,
          pending: true,
          project,
          title: "foo".into(),
          worktree: fixture.data.join("worktrees").join(thread.to_string()),
        });

      orchestrator.log().commit(|_| Ok(commit)).unwrap();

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
      .log()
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
          && !state.threads()[&thread].is_open()
      })
      .await;

    assert_eq!(
      state.threads()[&recent].worktree_state,
      WorktreeState::Ready,
    );

    assert!(state.threads()[&recent].is_open());

    let worktree = state.threads()[&thread].worktree.clone();

    assert!(!worktree.exists());

    let thread = fixture.handle(thread);

    thread.send("foo").await.completes().await;

    assert_eq!(thread.thread().worktree_state, WorktreeState::Ready);

    assert!(worktree.exists());
  }

  #[tokio::test]
  async fn rewind() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let first = thread.send("baz").await;

    let second = thread.send("tool").await;

    second.completes().await;

    fixture
      .wait(|state| !state.threads()[&thread.id].changes.is_empty())
      .await;

    let checkout = thread.checkout().await;

    let foo = checkout.path().join("foo");

    let prefix = format!("refs/mikage/checkpoints/{}", thread.id);

    let references = || {
      Checkout::new(&fixture.repository).git(&[
        "for-each-ref",
        "--format=%(refname) %(objectname)",
        &prefix,
      ])
    };

    let rewind = |run: RunHandle<'_>, files| {
      orchestrator.rewind(CommandId::generate(), run.id, files)
    };

    assert_eq!(
      references(),
      [first, second]
        .iter()
        .flat_map(|run| {
          let Run {
            checkpoint, end, ..
          } = run.run();

          [
            format!("{prefix}/{} {}", run.id, checkpoint.unwrap()),
            format!("{prefix}/{}-end {}", run.id, end.unwrap()),
          ]
        })
        .collect::<Vec<String>>()
        .join("\n"),
    );

    assert_eq!(checkout.read("foo"), "bar\n");

    rewind(second, true).await.unwrap();

    assert!(!foo.exists());

    let state = fixture.state();

    assert_eq!(
      state
        .runs()
        .iter()
        .map(|(id, run)| (*id, run.rewound))
        .collect::<Vec<(RunId, bool)>>(),
      [(first.id, false), (second.id, true)],
    );

    assert_eq!(state.threads()[&thread.id].changes, []);

    assert!(
      state
        .sessions()
        .values()
        .all(|session| session.state == SessionState::Ended)
    );

    assert_eq!(
      rewind(second, true).await.unwrap_err().to_string(),
      format!("run `{}` is already rewound", second.id),
    );

    let third = thread.send("echo").await;

    assert_eq!(
      third.completes().await.transcript,
      Transcript::from(vec![Item::Message {
        text: "This conversation continues from an earlier session that could \
               not be resumed. The conversation so far:\n\nUser: baz\n\n\
               Assistant: bar\n\nContinue from here. echo"
          .into(),
      }]),
    );

    let fourth = fixture.run(fixture.prompt(third.session(), "baz"));

    fourth.completes().await;

    assert_eq!(
      rewind(fourth, true).await.unwrap_err().to_string(),
      format!("run `{}` has no checkpoint", fourth.id),
    );

    rewind(fourth, false).await.unwrap();

    let kept = references();

    thread.close().await;

    fixture.wait(|_| !checkout.path().exists()).await;

    assert_eq!(references(), kept);

    orchestrator
      .delete_thread(CommandId::generate(), thread.id)
      .await
      .unwrap();

    fixture.wait(|_| references().is_empty()).await;
  }

  async fn commit_in(
    fixture: &Fixture,
    thread: ThreadHandle<'_>,
    branch: Option<&str>,
    publish: Publish,
  ) -> std::result::Result<String, String> {
    fixture
      .orchestrator
      .commit_changes(
        CommandId::generate(),
        thread.id,
        branch,
        None,
        Some("bar"),
        publish,
      )
      .unwrap();

    fixture
      .wait(|state| {
        !matches!(
          state.threads()[&thread.id].commit,
          Some(CommitState::Committing { .. })
        )
      })
      .await;

    match thread.thread().commit.unwrap() {
      CommitState::Committed { commit, .. } => Ok(commit),
      CommitState::Failed { message } => Err(message),
      CommitState::Committing { .. } => unreachable!(),
    }
  }

  fn contents(checkout: &Checkout) -> Vec<String> {
    fn files(directory: &Utf8Path) -> Vec<Utf8PathBuf> {
      let mut files = directory
        .read_dir_utf8()
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.file_name() != ".git")
        .flat_map(|entry| {
          if entry.file_type().unwrap().is_dir() {
            files(entry.path())
          } else {
            vec![entry.into_path()]
          }
        })
        .collect::<Vec<Utf8PathBuf>>();

      files.sort();

      files
    }

    let path = checkout.path();

    let repository = gix::open(path).unwrap();

    let references = checkout.git(&["show-ref", "--head"]);

    [
      checkout.git(&["ls-files", "--stage"]),
      checkout.git(&["status", "--branch", "--ignored", "--porcelain"]),
      std::fs::read_to_string(repository.common_dir().join("logs/refs/stash"))
        .unwrap_or_default(),
      std::fs::read_to_string(repository.git_dir().join("logs/HEAD")).unwrap(),
    ]
    .into_iter()
    .chain(
      references
        .lines()
        .filter(|line| !line.contains(" refs/mikage/"))
        .map(str::to_owned),
    )
    .chain(files(path).into_iter().map(|file| {
      format!(
        "{}: {}",
        file.strip_prefix(path).unwrap(),
        std::fs::read_to_string(&file).unwrap(),
      )
    }))
    .collect()
  }

  async fn drained(fixture: &Fixture) {
    let orchestrator = &fixture.orchestrator;

    let mut state = orchestrator.state();

    loop {
      state.borrow_and_update();

      if !orchestrator.log().store().any_effect(|_| true).unwrap() {
        return;
      }

      tokio::time::timeout(Fixture::DEADLINE, state.changed())
        .await
        .unwrap()
        .unwrap();
    }
  }

  async fn leaves_alone(fixture: &Fixture, thread: ThreadHandle<'_>) {
    let orchestrator = &fixture.orchestrator;

    let run = thread.send("baz").await;

    run.completes().await;

    let checkout = thread.checkout().await;

    let worktree = checkout.path();

    checkout
      .write("foo", "foo")
      .write("bar", "foo")
      .write(".gitignore", "baz")
      .commit("foo");

    checkout.write("foo", "bar").git(&["add", "foo"]);

    checkout
      .write("foo", "baz")
      .write("bar", "bar")
      .write("baz", "foo")
      .write("qux", "foo");

    let before = contents(&checkout);

    let rewind =
      |files| orchestrator.rewind(CommandId::generate(), run.id, files);

    assert_eq!(
      rewind(true).await.unwrap_err().to_string(),
      format!(
        "`{worktree}` is a project's folder or not a worktree mikage made, \
         so its files cannot be rewound"
      ),
    );

    assert!(!run.run().rewound);

    orchestrator.view_thread(run.id, thread.id).unwrap();

    rewind(false).await.unwrap();

    assert!(run.run().rewound);

    orchestrator
      .settle_inactive(Timestamp::now() + Duration::from_hours(8 * 24))
      .await;

    assert_eq!(thread.thread().state, ThreadState::Closed);

    orchestrator
      .reopen_thread(CommandId::generate(), thread.id)
      .unwrap();

    thread.becomes(WorktreeState::Ready).await;

    assert_eq!(contents(&checkout), before);

    checkout.git(&["reset", "--hard", "--quiet", "HEAD^"]);

    let before = contents(&checkout);

    orchestrator.archive_thread(thread.id, true).unwrap();

    assert_eq!(
      cleaned(
        fixture,
        &[
          (SettingKey::DeleteMerged, "true"),
          (SettingKey::DeleteUnchanged, "true"),
          (SettingKey::Keep, "tracked"),
        ],
      )
      .await
      .entries,
      [],
    );

    assert_eq!(contents(&checkout), before);

    orchestrator.archive_thread(thread.id, false).unwrap();

    checkout.write(".gitignore", "baz\nqux").commit("foo");

    let before = contents(&checkout);

    thread.close().await;

    orchestrator
      .reopen_thread(CommandId::generate(), thread.id)
      .unwrap();

    thread.becomes(WorktreeState::Ready).await;

    assert_eq!(contents(&checkout), before);

    let Thread { project, .. } = thread.thread();

    orchestrator
      .remove_project(CommandId::generate(), project, true)
      .await
      .unwrap();

    drained(fixture).await;

    assert_eq!(contents(&checkout), before);
  }

  #[tokio::test]
  async fn checkout() {
    let fixture = Fixture::default();

    let repository = Checkout::new(&fixture.repository);

    repository
      .write("foo", "foo")
      .write(".gitignore", "bar")
      .write(
        "mikage.toml",
        indoc::indoc! {r#"
          [worktree]
          clone = ["bar"]
          setup = ["echo foo > corge"]
        "#},
      )
      .commit("foo");

    repository.write("foo", "stash").git(&["stash", "--quiet"]);

    repository.write("foo", "staged").git(&["add", "foo"]);

    repository
      .write("foo", "unstaged")
      .write("bar", "ignored")
      .write("baz", "untracked");

    let before = contents(&repository);

    let project = fixture.project().await;

    let thread = fixture.create_in(project, "foo", Placement::Checkout).await;

    let checkout = thread.checkout().await;

    assert_eq!(checkout.path(), repository.path());

    let Thread {
      base,
      branch,
      worktree_state,
      ..
    } = thread.thread();

    assert_eq!(
      (base, branch, worktree_state),
      (
        Some(repository.git(&["rev-parse", "HEAD"])),
        Some(repository.git(&["branch", "--show-current"])),
        WorktreeState::Ready,
      ),
    );

    assert!(
      !fixture
        .orchestrator
        .log()
        .store()
        .records(0)
        .unwrap()
        .iter()
        .any(|record| matches!(record.event, Event::WorktreeBranched { .. })),
    );

    let run = thread.send("baz").await;

    assert!(run.completes().await.checkpoint.is_some());

    assert_eq!(contents(&repository), before);

    leaves_alone(&fixture, thread).await;
  }

  #[tokio::test]
  async fn checkout_bases() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let repository = Checkout::new(&fixture.repository);

    let project = fixture.project().await;

    let foo = fixture.create_in(project, "foo", Placement::Checkout).await;

    foo.checkout().await;

    repository.write("foo", "bar\n").commit("foo");

    let bar = fixture.create_in(project, "bar", Placement::Checkout).await;

    bar.checkout().await;

    repository.write("bar", "baz\n");

    for thread in [foo, bar] {
      orchestrator.0.worktrees.refresh(thread.id).await.unwrap();
    }

    let paths = |thread: ThreadHandle<'_>| {
      thread
        .thread()
        .changes
        .into_iter()
        .map(|change| change.path)
        .collect::<Vec<String>>()
    };

    assert_eq!(paths(foo), ["bar", "foo"]);

    assert_eq!(paths(bar), ["bar"]);
  }

  #[tokio::test]
  async fn checkout_commit() {
    let fixture = Fixture::default();

    let repository = Checkout::new(&fixture.repository);

    let remote = Checkout::new(&fixture.repository.with_file_name("remote"));

    repository.git(&["init", "-q", "--bare", remote.path().as_str()]);

    repository.git(&["remote", "add", "bar", remote.path().as_str()]);

    repository.git(&["branch", "-M", "main"]);

    let thread = fixture
      .create_in(fixture.project().await, "foo", Placement::Checkout)
      .await;

    thread.checkout().await;

    repository.write("foo", "bar\n").git(&["add", "foo"]);

    repository.write("foo", "baz\n").write("bar", "bar\n");

    assert_eq!(
      commit_in(&fixture, thread, Some("main"), Publish::Commit).await,
      Ok(repository.git(&["rev-parse", "HEAD"])),
    );

    assert_eq!(repository.git(&["status", "--porcelain"]), "");

    repository.git(&["checkout", "-q", "-b", "qux"]);

    repository.write("qux", "foo\n");

    let commit = commit_in(&fixture, thread, None, Publish::Push)
      .await
      .unwrap();

    assert_eq!(
      remote.git(&["for-each-ref", "--format=%(refname) %(objectname)"]),
      format!("refs/heads/qux {commit}"),
    );
  }

  #[tokio::test]
  async fn checkout_commit_refused() {
    let fixture = Fixture::default();

    let repository = Checkout::new(&fixture.repository);

    let path = repository.path();

    repository.git(&["branch", "-M", "main"]);

    repository.git(&["remote", "add", "bar", "/qux"]);

    repository.git(&["checkout", "-q", "-b", "qux"]);

    repository.write("qux", "foo\n").commit("qux");

    repository.git(&["checkout", "-q", "main"]);

    repository.write("foo", "foo\n").commit("foo");

    let thread = fixture
      .create_in(fixture.project().await, "foo", Placement::Checkout)
      .await;

    thread.checkout().await;

    repository.write("foo", "bar\n").git(&["add", "foo"]);

    repository.write("foo", "baz\n").write("bar", "bar\n");

    let refused = async |branch, publish, message: String| {
      let before = contents(&repository);
      assert_eq!(
        commit_in(&fixture, thread, branch, publish).await,
        Err(message),
      );
      assert_eq!(contents(&repository), before);
    };

    refused(
      None,
      Publish::Commit,
      format!(
        "`main` is the default branch of `{path}`: commit to it from the app \
         or with `mikage thread commit --branch main`"
      ),
    )
    .await;

    refused(
      Some("main"),
      Publish::PullRequest,
      "Cannot create a pull request from `main`, the default branch.".into(),
    )
    .await;

    refused(
      Some("foo"),
      Publish::Commit,
      format!("`{path}` is no longer on `foo`: nothing was committed"),
    )
    .await;

    let hook = path.join(".git/hooks/pre-commit");

    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();

    std::fs::write(&hook, "#!/bin/sh\necho foo >&2\nexit 1\n").unwrap();

    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755))
      .unwrap();

    refused(
      Some("main"),
      Publish::Commit,
      "`git commit --quiet --message bar` failed: foo".into(),
    )
    .await;

    std::fs::remove_file(hook).unwrap();

    repository.git(&["checkout", "-q", "--detach"]);

    refused(
      Some("main"),
      Publish::Commit,
      format!("`{path}` is no longer on `main`: nothing was committed"),
    )
    .await;

    refused(
      None,
      Publish::Commit,
      format!("`{path}` is not on a branch: switch to one before committing"),
    )
    .await;

    repository.git(&["checkout", "-q", "main"]);

    repository.write("qux", "bar\n").commit("qux");

    process::Command::new("git")
      .args(["-C", path.as_str(), "merge", "--quiet", "qux"])
      .output()
      .unwrap();

    refused(
      Some("main"),
      Publish::Commit,
      format!(
        "`{path}` is in the middle of a merge: finish or abort it before \
         committing"
      ),
    )
    .await;

    let before = contents(&repository);

    thread.send("baz").await.completes().await;

    assert_eq!(contents(&repository), before);
  }

  #[tokio::test]
  async fn checkout_follows() {
    let fixture = Fixture::new(Timing {
      poll: Duration::from_millis(1),
      ..Timing::default()
    });

    let repository = Checkout::new(&fixture.repository);

    let thread = fixture
      .create_in(fixture.project().await, "foo", Placement::Checkout)
      .await;

    thread.checkout().await;

    for (args, branch) in [
      (vec!["checkout", "-q", "-b", "foo"], Some("foo")),
      (vec!["checkout", "-q", "--detach"], None),
    ] {
      repository.git(&args);

      fixture
        .wait(|state| state.threads()[&thread.id].branch.as_deref() == branch)
        .await;
    }
  }

  #[tokio::test]
  async fn checkout_refused() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = fixture.project().await;

    let refused = async |project, expected: String| {
      assert_eq!(
        orchestrator
          .create_thread(
            CommandId::generate(),
            project,
            "foo",
            Placement::Checkout,
          )
          .await
          .unwrap_err()
          .to_string(),
        expected,
      );
    };

    refused(
      orchestrator.open_scratch().await.unwrap(),
      "a thread without a project needs a new worktree".into(),
    )
    .await;

    let repository = Checkout::new(&fixture.repository);

    repository.git(&["update-ref", "-d", "HEAD"]);

    refused(
      project,
      format!(
        "git repository `{}` has no commits: commit once before opening it",
        repository.path(),
      ),
    )
    .await;
  }

  #[tokio::test]
  async fn worktree_opened_as_project() {
    let fixture = Fixture::default();

    let thread = fixture.start().await;

    let checkout = thread.checkout().await;

    fixture
      .orchestrator
      .open_project(checkout.path())
      .await
      .unwrap();

    leaves_alone(&fixture, thread).await;
  }

  #[tokio::test]
  async fn thread_in_project_root() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let worktree = fixture.data.join("worktrees/foo");

    Checkout::new(&fixture.repository).git(&[
      "worktree",
      "add",
      "--quiet",
      worktree.as_str(),
    ]);

    let project = orchestrator.open_project(&worktree).await.unwrap();

    let thread = ThreadId::generate();

    let add = Effect::AddWorktree {
      request: WorktreeRequest::default(),
      thread,
    };

    orchestrator
      .log()
      .commit(|_| {
        Ok(
          Commit::new()
            .effect(add.enqueue(CommandId::generate()))
            .event(Event::ThreadCreated {
              id: thread,
              parent: None,
              pending: true,
              project,
              title: "foo".into(),
              worktree: worktree.clone(),
            }),
        )
      })
      .unwrap();

    let thread = fixture.handle(thread);

    let head = Repository::head(&worktree).await.unwrap();

    let Thread { base, branch, .. } =
      thread.becomes(WorktreeState::Ready).await;

    assert_eq!((base, branch), (Some(head), Some("foo".into())));

    leaves_alone(&fixture, thread).await;
  }

  #[tokio::test]
  async fn rewind_race() {
    let fixture = Fixture::new(Timing {
      backoff: Duration::from_millis(1),
      ..Timing::default()
    });

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let run = thread.send("tool").await;

    run.completes().await;

    let worktree = thread.thread().worktree;

    assert!(worktree.join("foo").exists());

    let (rewound, queued) = tokio::join!(
      orchestrator.rewind(CommandId::generate(), run.id, true),
      thread.send("foo"),
    );

    rewound.unwrap();

    let checkpoint = queued.completes().await.checkpoint.unwrap();

    assert!(!worktree.join("foo").exists());

    std::fs::remove_dir_all(&worktree).unwrap();

    assert_eq!(
      orchestrator
        .rewind(CommandId::generate(), queued.id, true)
        .await
        .unwrap_err()
        .to_string(),
      format!(
        "failed to rewind the files: `git read-tree --reset -u {checkpoint}` \
         failed: fatal: cannot change to '{worktree}': No such file or \
         directory",
      ),
    );
  }

  #[tokio::test]
  async fn rewind_shared() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let parent = fixture.start().await;

    let run = parent.send("baz").await;

    let (task, _, child) = parent.delegate("wait").await.unwrap();

    run.completes().await;

    child.starts().await;

    let rewind = || orchestrator.rewind(CommandId::generate(), run.id, true);

    let message = format!(
      "thread `{}` shares its worktree with a queued or running run",
      parent.id,
    );

    assert_eq!(rewind().await.unwrap_err().to_string(), message);

    orchestrator
      .commit_changes(
        CommandId::generate(),
        parent.id,
        None,
        None,
        Some("foo"),
        Publish::Commit,
      )
      .unwrap();

    let failed = Some(CommitState::Failed { message });

    fixture
      .wait(|state| state.threads()[&parent.id].commit == failed)
      .await;

    orchestrator.cancel_task(task).await.unwrap();

    child.cancelled().await;

    rewind().await.unwrap();
  }

  #[tokio::test]
  async fn fork() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let first = thread.send("baz").await;

    let second = thread.send("tool").await;

    second.completes().await;

    let source = thread.checkout().await;

    source.write("foo", "qux\n");

    let fork = fixture.handle(
      orchestrator
        .fork_thread(CommandId::generate(), thread.id, Some(second.id))
        .await
        .unwrap(),
    );

    let checkout = fork.checkout().await;

    let Thread {
      changes,
      fork: origin,
      title,
      ..
    } = fork.thread();

    assert_eq!(title, "foo fork");

    assert_eq!(
      origin,
      Some(Fork {
        runs: vec![first.id, second.id],
        side: false,
        thread: thread.id,
      }),
    );

    assert_eq!(
      changes,
      [FileChange {
        additions: 1,
        deletions: 0,
        path: "foo".into(),
      }],
    );

    assert_eq!(checkout.read("foo"), "bar\n");

    assert_eq!(
      checkout.git(&["rev-parse", "HEAD"]),
      source.git(&["rev-parse", "HEAD"]),
    );

    let third = fork.send("echo").await;

    assert_eq!(
      third.completes().await.transcript,
      Transcript::from(vec![Item::Message {
        text: "This conversation continues from an earlier session that could \
               not be resumed. The conversation so far:\n\nUser: baz\n\n\
               Assistant: bar\n\nUser: tool\n\nAssistant: \n\nContinue \
               from here. echo"
          .into(),
      }]),
    );

    let id = CommandId::generate();

    let again = fixture
      .handle(orchestrator.fork_thread(id, fork.id, None).await.unwrap());

    assert_eq!(
      orchestrator
        .execute(
          Some(id),
          Command::ForkThread {
            run: None,
            thread: fork.id,
          },
        )
        .await
        .unwrap(),
      Response::ThreadCreated { thread: again.id },
    );

    again.checkout().await;

    assert_eq!(
      again.thread().fork,
      Some(Fork {
        runs: vec![first.id, second.id, third.id],
        side: false,
        thread: fork.id,
      }),
    );

    for (thread, run, expected) in [
      (
        fork,
        Some(first.id),
        format!("run `{}` not found", first.id),
      ),
      (
        again,
        None,
        format!("thread `{}` has no finished run to fork", again.id),
      ),
    ] {
      assert_eq!(
        orchestrator
          .fork_thread(CommandId::generate(), thread.id, run)
          .await
          .unwrap_err()
          .to_string(),
        expected,
      );
    }
  }

  #[tokio::test]
  async fn side_chat() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let parent = fixture.start().await;

    let start = async |text: &str| {
      let response = orchestrator
        .execute(
          Some(CommandId::generate()),
          Command::StartSideChat {
            attachments: Vec::new(),
            text: text.parse().unwrap(),
            thread: parent.id,
          },
        )
        .await?;

      let Response::ThreadCreated { thread } = response else {
        unreachable!()
      };

      Ok::<ThreadId, Error>(thread)
    };

    assert_eq!(
      start("foo").await.unwrap_err().to_string(),
      format!("thread `{}` has not started", parent.id),
    );

    let finished = parent.send("baz").await;

    finished.completes().await;

    let running = parent.send("wait").await;

    running.says("wait").await;

    let side = fixture.handle(start("echo").await.unwrap());

    let asked = fixture.state().runs_of(side.id).next().unwrap().0;

    assert_eq!(
      fixture.run(asked).completes().await.transcript,
      Transcript::from(vec![Item::Message {
        text: "This is a side chat about another conversation, which goes on \
               without it in this same checkout. That conversation so far:\n\n\
               User: baz\n\nAssistant: bar\n\nUser: wait\n\nAssistant \
               (still working): wait\n\nAnswer the message below. Leave files, \
               git and running processes as they are unless it asks you to \
               change them. echo"
          .into(),
      }]),
    );

    running.is(&RunState::Running);

    assert_eq!(side.thread().worktree, parent.thread().worktree);

    running.cancel().await;

    running.cancelled().await;

    let empty = fixture.handle(start("").await.unwrap());

    assert_eq!(empty.thread().title, "Side chat");

    assert!(!fixture.state().active(empty.id));

    let rewind =
      || orchestrator.rewind(CommandId::generate(), finished.id, true);

    side.send("tool").await.completes().await;

    assert_eq!(
      rewind().await.unwrap_err().to_string(),
      format!(
        "thread `{}` shares its worktree with a side chat, so its files \
         cannot be restored; delete the side chat or rewind only the \
         conversation",
        parent.id,
      ),
    );

    orchestrator
      .delete_thread(CommandId::generate(), side.id)
      .await
      .unwrap();

    rewind().await.unwrap();

    parent.checkout().await;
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
      Fake::acp(),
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

    let thread = fixture.thread().await;

    assert_eq!(
      orchestrator
        .send(
          CommandId::generate(),
          thread,
          "bar".parse().unwrap(),
          "foo".into(),
          Vec::new(),
          SendMode::Queue,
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
      Fake::acp(),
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

    orchestrator.0.harnesses.recheck().await;

    std::fs::write(&path, "").unwrap();

    orchestrator.0.harnesses.recheck().await;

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
      Fake::acp(),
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

    let thread = fixture.start().await;

    let run = thread.prompt("foo").harness("auth").send().await;

    run.fails("`auth` is not signed in").await;

    assert_eq!(
      fixture.state().harnesses()[&"auth".parse::<HarnessName>().unwrap()],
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
    let fixture = Fixture::with_harnesses(vec![Fixture::harness(
      "foo",
      &[("FAKE_AGENT_ERROR", r#"{"code":-32603,"message":"bar"}"#)],
    )]);

    fixture
      .start()
      .await
      .send("foo")
      .await
      .fails(
        "failed to open session with `foo`: agent returned error for \
         `session/new`: bar",
      )
      .await;
  }

  #[tokio::test]
  async fn view_thread() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let run = thread.send("foo").await;

    run.completes().await;

    assert_eq!(fixture.state().unread(thread.id), Some(run.id));

    orchestrator.view_thread(run.id, thread.id).unwrap();

    orchestrator.view_thread(run.id, thread.id).unwrap();

    assert_eq!(fixture.state().unread(thread.id), None);

    assert_eq!(thread.thread().viewed, Some(run.id));

    orchestrator.mark_unread(thread.id).unwrap();

    orchestrator.mark_unread(thread.id).unwrap();

    assert_eq!(fixture.state().unread(thread.id), Some(run.id));
  }

  #[tokio::test]
  async fn diff() {
    let fixture = Fixture::default();

    let repository = Checkout::new(&fixture.repository);

    let thread = fixture.start().await;

    thread.send("foo").await.completes().await;

    let head = repository.git(&["rev-parse", "HEAD"]);

    repository.write("bar", "bar").commit("bar");

    let others = [fixture.start().await, fixture.start().await];

    for other in others {
      other.checkout().await;
    }

    others[1].close().await;

    thread.send("tool").await.completes().await;

    fixture
      .wait(|state| !state.threads()[&thread.id].changes.is_empty())
      .await;

    assert_eq!(
      thread.thread().changes,
      [FileChange {
        additions: 1,
        deletions: 0,
        path: "foo".into(),
      }],
    );

    assert_eq!(thread.thread().base, Some(head));

    for other in others {
      assert_eq!(other.thread().changes, []);
    }

    assert_eq!(
      fixture
        .orchestrator
        .0
        .worktrees
        .diff(thread.id, &DiffOptions::default())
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
    async fn case(
      fixture: &Fixture,
      thread: ThreadId,
      options: DiffOptions,
      expected: Result<&[&str], &str>,
    ) {
      let actual = fixture
        .orchestrator
        .0
        .worktrees
        .diff(thread, &options)
        .await
        .map(|files| {
          files
            .into_iter()
            .map(|file| file.path)
            .collect::<Vec<String>>()
        })
        .map_err(|error| error.to_string());

      assert_eq!(
        actual,
        expected
          .map(|paths| paths.iter().map(ToString::to_string).collect())
          .map_err(str::to_owned),
        "{options:?}",
      );
    }

    let fixture = Fixture::default();

    let thread = fixture.start().await;

    thread
      .checkout()
      .await
      .write("foo", "foo\n")
      .commit("foo")
      .write("foo", "foo \n")
      .write("bar", "bar\n");

    let error = "no common commit between `baz` and HEAD";

    let (all, uncommitted) = (DiffScope::default(), DiffScope::Uncommitted);

    for (base, ignore_whitespace, scope, expected) in [
      (None, false, all, Ok(&["bar", "foo"][..])),
      (None, true, all, Ok(&["bar", "foo"])),
      (None, true, uncommitted, Ok(&["bar"])),
      (None, false, uncommitted, Ok(&["bar", "foo"])),
      (Some("HEAD"), true, all, Ok(&["bar"])),
      (Some("baz"), false, all, Err(error)),
    ] {
      let options = DiffOptions {
        base: base.map(str::to_owned),
        ignore_whitespace,
        scope,
      };

      case(&fixture, thread.id, options, expected).await;
    }

    assert_eq!(
      thread
        .thread()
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

    let thread = fixture.start().await;

    let first = thread.send("foo").await;

    let second = thread.send("tool").await;

    let (first_run, second_run) =
      (first.completes().await, second.completes().await);

    assert_eq!(first_run.changes, []);

    assert_eq!(
      second_run.changes,
      [FileChange {
        additions: 1,
        deletions: 0,
        path: "foo".into(),
      }],
    );

    let tree = |commit: Option<String>| {
      Checkout::new(&fixture.repository)
        .git(&["rev-parse", &format!("{}^{{tree}}", commit.unwrap())])
    };

    assert_eq!(tree(first_run.end), tree(second_run.checkpoint));

    let turn = async |thread: ThreadHandle<'_>, run| {
      fixture
        .orchestrator
        .0
        .worktrees
        .diff(
          thread.id,
          &DiffOptions {
            scope: DiffScope::Turn { run },
            ..DiffOptions::default()
          },
        )
        .await
        .map_err(|error| error.to_string())
    };

    assert_eq!(turn(thread, first.id).await.unwrap(), []);

    assert_eq!(
      turn(thread, second.id).await.unwrap(),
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

    let other = fixture.start().await;

    other.checkout().await;

    let unknown = RunId::generate();

    let prompted = fixture.run(fixture.prompt(second.session(), "foo"));

    prompted.completes().await;

    for (thread, run, expected) in [
      (
        other,
        second.id,
        format!("run `{}` is not in thread `{}`", second.id, other.id),
      ),
      (thread, unknown, format!("run `{unknown}` not found")),
      (
        thread,
        prompted.id,
        format!("run `{}` has no turn diff", prompted.id),
      ),
    ] {
      assert_eq!(turn(thread, run).await.unwrap_err(), expected);
    }
  }

  #[tokio::test]
  async fn commit() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let repository = Checkout::new(&fixture.repository);

    let sibling = |name| fixture.repository.with_file_name(name);

    let diff = async |thread: ThreadHandle<'_>| {
      orchestrator
        .0
        .worktrees
        .diff(thread.id, &DiffOptions::default())
        .await
        .unwrap();
    };

    let foo = |additions| {
      [FileChange {
        additions,
        deletions: 0,
        path: "foo".into(),
      }]
    };

    let (local, checkout) = open(&fixture, "bar").await;

    assert_eq!(local.thread().branch.as_deref(), Some("mikage/bar"));

    assert_eq!(
      orchestrator
        .execute(
          None,
          Command::Commit {
            branch: None,
            files: None,
            message: None,
            publish: Publish::Push,
            thread: local.id,
          },
        )
        .await
        .unwrap_err()
        .to_string(),
      format!("thread `{}` has no remote to push to", local.id),
    );

    for (content, additions) in [("bar\n", 1), ("bar\nbaz\n", 2)] {
      checkout.write("foo", content);

      diff(local).await;

      assert_eq!(local.thread().changes, foo(additions));

      assert!(local.thread().uncommitted);
    }

    let thread = settled(&fixture, local, Some(" baz "), Publish::Commit).await;

    assert_eq!(
      thread.commit,
      Some(CommitState::Committed {
        commit: checkout.git(&["rev-parse", "HEAD"]),
        pushed: false,
      }),
    );

    assert!(!thread.uncommitted);

    assert_eq!(checkout.git(&["log", "-1", "--format=%s"]), "baz");

    assert_eq!(
      settled(&fixture, local, None, Publish::Commit).await.commit,
      Some(CommitState::Failed {
        message: format!("no changes to commit in `{}`", checkout.path()),
      }),
    );

    checkout.git(&["rm", "-q", "--cached", "foo"]);

    diff(local).await;

    assert_eq!(local.thread().changes, foo(2));

    assert!(local.thread().uncommitted);

    let remote = Checkout::new(&sibling("remote"));

    repository.git(&["init", "-q", "--bare", remote.path().as_str()]);

    for name in ["backup", "origin"] {
      repository.git(&["remote", "add", name, remote.path().as_str()]);
    }

    let (pushed, checkout) = open(&fixture, "qux").await;

    let branch = pushed.thread().branch.unwrap();

    assert_eq!(pushed.thread().remote.as_deref(), Some("origin"));

    checkout.write("bar", "bar\n");

    let thread = settled(&fixture, pushed, None, Publish::Push).await;

    let head = checkout.git(&["rev-parse", "HEAD"]);

    assert_eq!(
      thread.commit,
      Some(CommitState::Committed {
        commit: head.clone(),
        pushed: true,
      }),
    );

    assert_eq!(remote.git(&["rev-parse", &branch]), head);

    assert_eq!(checkout.git(&["log", "-1", "--format=%s"]), "Foo bar");

    let nowhere = sibling("nowhere");

    repository.git(&["remote", "set-url", "origin", nowhere.as_str()]);

    checkout.write("bar", "baz\n");

    diff(pushed).await;

    assert_eq!(local.thread().changes, foo(2));

    let thread = settled(&fixture, pushed, None, Publish::Push).await;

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

    repository.git(&["remote", "set-url", "origin", remote.path().as_str()]);

    let thread = settled(&fixture, pushed, None, Publish::Push).await;

    let head = checkout.git(&["rev-parse", "HEAD"]);

    assert_eq!(
      thread.commit,
      Some(CommitState::Committed {
        commit: head.clone(),
        pushed: true,
      }),
    );

    assert_eq!(remote.git(&["rev-parse", &branch]), head);
  }

  #[tokio::test]
  async fn commit_files() {
    let fixture = Fixture::default();

    let (thread, checkout) = open(&fixture, "foo").await;

    checkout.write("bar", "bar\n").write("baz", "baz\n");

    let chosen = |files: &[&str]| {
      fixture.orchestrator.execute(
        None,
        Command::Commit {
          branch: None,
          files: Some(files.iter().map(|file| (*file).into()).collect()),
          message: Some("foo".into()),
          publish: Publish::Commit,
          thread: thread.id,
        },
      )
    };

    assert_eq!(
      chosen(&[]).await.unwrap_err().to_string(),
      "choose at least one file to commit",
    );

    chosen(&["baz"]).await.unwrap();

    fixture
      .wait(|state| {
        matches!(
          state.threads()[&thread.id].commit,
          Some(CommitState::Committed { .. })
        )
      })
      .await;

    assert!(thread.thread().uncommitted);

    assert_eq!(checkout.git(&["status", "--porcelain"]), "?? bar");
  }

  #[tokio::test]
  async fn defaults() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = fixture.project().await;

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

    let thread = fixture.create(project, "foo").await;

    let Response::RunQueued { run } = orchestrator
      .execute(
        None,
        Command::Send {
          attachments: Vec::new(),
          harness: None,
          mode: SendMode::Queue,
          text: "foo".parse().unwrap(),
          thread: thread.id,
        },
      )
      .await
      .unwrap()
    else {
      unreachable!()
    };

    let run = fixture.run(run);

    run.completes().await;

    let state = fixture.state();

    assert_eq!(state.threads()[&thread.id].harness, Some(bar.clone()));

    assert_eq!(
      state.threads()[&thread.id].config,
      [("foo".into(), "baz".into())].into(),
    );

    assert_eq!(state.sessions()[&run.session()].options[0].current, "baz",);

    let chosen = fixture.create(project, "bar").await;

    orchestrator
      .configure(chosen.id, "foo".into(), "foo".into())
      .await
      .unwrap();

    let session = orchestrator
      .start_session(
        chosen.id,
        &orchestrator.harness_of(chosen.id, None).unwrap(),
      )
      .await
      .unwrap();

    let state = fixture.state();

    assert_eq!(state.sessions()[&session].harness, bar);

    assert_eq!(state.sessions()[&session].options[0].current, "foo");

    assert_eq!(
      state.threads()[&chosen.id].config,
      [("foo".into(), "foo".into())].into(),
    );
  }

  #[tokio::test]
  async fn delegate_wakes_parent() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let parent = fixture.start().await;

    parent.send("foo").await.completes().await;

    let command = Command::Delegate {
      harness: "foo".parse().unwrap(),
      parent: parent.id,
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
        state.tasks()[&task].wake().is_some_and(|wake| {
          matches!(state.runs()[&wake].state, RunState::Completed { .. })
        })
      })
      .await;

    assert_eq!(state.tasks().len(), 1);

    assert_eq!(state.threads()[&thread].parent, Some(parent.id));

    assert_eq!(
      state.threads()[&thread].worktree,
      state.threads()[&parent.id].worktree,
    );

    let task_ = &state.tasks()[&task];

    assert_eq!(task_.parent_run, None);

    assert_eq!(
      task_.outcome(),
      Some(&TaskOutcome::Completed {
        result: "bar".into(),
      }),
    );

    let wake = &state.runs()[&task_.wake().unwrap()];

    assert_eq!(wake.origin, Origin::Task { task });

    assert_eq!(wake.thread, parent.id);

    assert_eq!(
      wake.prompt,
      format!(
        "<task_result task=\"{task}\" thread=\"{thread}\" title=\"baz\" \
         status=\"completed\">\nbar\n</task_result>"
      ),
    );

    let session = orchestrator.live(thread).unwrap();

    orchestrator.end_session(session).await.unwrap();

    fixture.handle(thread).close().await;

    assert_eq!(
      orchestrator
        .log()
        .store()
        .claim(Timestamp::from(i64::MAX))
        .unwrap(),
      None,
    );

    assert!(state.threads()[&parent.id].worktree.exists());
  }

  #[tokio::test]
  async fn delegate_follows_steer() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let parent = fixture.start().await;

    parent.send("foo").await;

    let (steered, child, run) = parent.delegate("wait").await.unwrap();

    run.starts().await;

    orchestrator
      .message(
        CommandId::generate(),
        parent.id,
        child.id,
        "foo".into(),
        true,
      )
      .await
      .unwrap();

    let (stopped, _, run) = parent.delegate("wait").await.unwrap();

    run.starts().await;

    orchestrator.stop(run.id).await.unwrap();

    let state = fixture
      .wait(|state| {
        [steered, stopped]
          .iter()
          .all(|task| state.tasks()[task].outcome().is_some())
      })
      .await;

    assert_eq!(
      [steered, stopped].map(|task| state.tasks()[&task].outcome().cloned()),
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

    let parent = fixture.start().await;

    parent.send("foo").await;

    let (_, child, _) = parent.delegate("wait").await.unwrap();

    let (_, grandchild, _) = child.delegate("wait").await.unwrap();

    for _ in 0..3 {
      parent.delegate("wait").await.unwrap();
    }

    for (thread, expected) in [
      (
        grandchild,
        "threads may delegate at most 2 levels deep".to_owned(),
      ),
      (
        parent,
        format!("thread `{}` already has 4 running tasks", parent.id),
      ),
    ] {
      assert_eq!(
        thread.delegate("wait").await.err().unwrap().to_string(),
        expected,
      );
    }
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

    let start = async |harness: &str, config: &[&str]| {
      let thread = fixture.thread().await;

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

    let project = fixture.project().await;

    orchestrator
      .0
      .harnesses
      .configure(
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

    let other = fixture.create(project, "foo").await;

    orchestrator
      .start_session(other.id, &"foo".parse().unwrap())
      .await
      .unwrap();

    let parent = fixture.create(project, "foo").await;

    orchestrator
      .configure(parent.id, "mode".into(), "plan".into())
      .await
      .unwrap();

    orchestrator
      .start_session(parent.id, &"foo".parse().unwrap())
      .await
      .unwrap();

    let agent = fixture.create(project, "bar").await;

    orchestrator
      .configure(agent.id, "mode".into(), "agent".into())
      .await
      .unwrap();

    orchestrator
      .start_session(agent.id, &"bar".parse().unwrap())
      .await
      .unwrap();

    let children = [(parent, "foo"), (parent, "bar"), (agent, "bar")].map(
      |(parent, harness)| {
        let Response::Delegated { thread, .. } = orchestrator
          .delegate(
            CommandId::generate(),
            Delegation {
              harness: harness.parse().unwrap(),
              parent: parent.id,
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

    let parent = fixture.start().await;

    let busy = parent.send("wait").await;

    busy.starts().await;

    let (task, _, _) = parent.delegate("foo").await.unwrap();

    let wake = fixture
      .wait(|state| state.tasks()[&task].wake().is_some())
      .await
      .tasks()[&task]
      .wake()
      .unwrap();

    fixture.orchestrator.acknowledge(task).unwrap();

    busy.cancel().await;

    assert_eq!(
      fixture.state().tasks()[&task].delivery(),
      Some(Delivery::Acknowledged),
    );

    fixture.run(wake).is(&RunState::Cancelled);
  }

  #[tokio::test]
  async fn cancel_task() {
    let fixture = Fixture::default();

    let parent = fixture.start().await;

    let busy = parent.send("wait").await;

    busy.starts().await;

    let (task, child, run) = parent.delegate("wait").await.unwrap();

    let (grandtask, _, grandrun) = child.delegate("wait").await.unwrap();

    run.starts().await;

    grandrun.starts().await;

    fixture.orchestrator.cancel_task(task).await.unwrap();

    run.cancelled().await;

    grandrun.cancelled().await;

    busy.is(&RunState::Running);

    let state = fixture.state();

    assert_eq!(state.tasks()[&task].parent_run, Some(busy.id));

    for task in [task, grandtask] {
      assert_eq!(
        state.tasks()[&task].state,
        TaskState::Ended {
          delivery: Delivery::Undelivered,
          outcome: TaskOutcome::Cancelled,
        },
      );
    }
  }

  #[tokio::test]
  async fn message() {
    let fixture = Fixture::default();

    let parent = fixture.start().await;

    parent.send("wait").await;

    let (_, child, run) = parent.delegate("wait").await.unwrap();

    run.starts().await;

    let message = async |thread: ThreadHandle<'_>, text: &str, interrupt| {
      fixture
        .orchestrator
        .message(
          CommandId::generate(),
          parent.id,
          thread.id,
          text.into(),
          interrupt,
        )
        .await
        .map(|run| fixture.run(run))
    };

    let queued = message(child, "foo", false).await.unwrap();

    queued.is(&RunState::Queued);

    message(child, "bar", true).await.unwrap();

    run.cancelled().await;

    assert_eq!(queued.run().origin, Origin::Agent { thread: parent.id },);

    let idle = fixture.start().await;

    assert_eq!(
      message(idle, "foo", false).await.err().unwrap().to_string(),
      format!("thread `{}` has not started a session yet", idle.id),
    );
  }

  #[tokio::test]
  async fn attachments() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.thread().await;

    let path = fixture.repository.join("baz");

    let attachment = path.as_str().parse::<Attachment>().unwrap();

    let send = || {
      orchestrator.send(
        CommandId::generate(),
        thread,
        "bar".parse().unwrap(),
        "link".into(),
        vec![attachment.clone()],
        SendMode::Queue,
      )
    };

    assert_eq!(
      send().await.unwrap_err().to_string(),
      format!("attachment `{path}` is not a file"),
    );

    std::fs::write(&path, "").unwrap();

    assert_eq!(
      send().await.unwrap_err().to_string(),
      "'baz' is empty or could not be read.",
    );

    std::fs::write(&path, "qux").unwrap();

    let run = send().await.unwrap();

    let run = fixture.run(run).completes().await;

    assert_eq!(run.attachments, vec![attachment]);

    assert_eq!(
      run.transcript,
      vec![Item::Message {
        text: format!("file://{path}"),
      }]
      .into(),
    );
  }

  #[tokio::test]
  async fn queue() {
    let fixture = Fixture::default();

    let thread = fixture.start().await;

    let first = thread.send("wait").await;

    let second = thread.send("bar").await;

    let third = thread.send("baz").await;

    first.starts().await;

    second.is(&RunState::Queued);

    second.cancel().await;

    let fourth = thread.prompt("wait").interrupt().send().await;

    fourth.starts().await;

    first.is(&CANCELLED);

    second.is(&RunState::Cancelled);

    third.is(&RunState::Queued);

    fourth.cancel().await;

    third.completes().await;

    fourth.is(&CANCELLED);
  }

  #[tokio::test]
  async fn reorder() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let execute = async |command: Command| {
      orchestrator
        .execute(None, command)
        .await
        .map(|_| ())
        .map_err(|error| error.to_string())
    };

    let order = || {
      fixture
        .state()
        .conversation(thread.id)
        .into_iter()
        .map(|(id, _)| id)
        .collect::<Vec<RunId>>()
    };

    let first = thread.send("wait").await;

    let second = thread.send("foo").await;

    let third = thread.send("bar").await;

    let fourth = thread.send("baz").await;

    first.starts().await;

    execute(Command::MoveRun {
      before: Some(second.id),
      run: fourth.id,
    })
    .await
    .unwrap();

    execute(Command::SteerRun { run: third.id }).await.unwrap();

    second.completes().await;

    first.is(&CANCELLED);

    assert_eq!(order(), [first.id, third.id, fourth.id, second.id]);

    let fifth = thread.send("wait").await;

    let sixth = thread.send("foo").await;

    let seventh = thread.send("bar").await;

    fifth.starts().await;

    orchestrator.stop(fifth.id).await.unwrap();

    fifth.cancelled().await;

    assert!(thread.thread().paused());

    execute(Command::SteerRun { run: seventh.id })
      .await
      .unwrap();

    sixth.completes().await;

    assert_eq!(order()[4..], [fifth.id, seventh.id, sixth.id]);

    assert_eq!(
      execute(Command::MoveRun {
        before: None,
        run: first.id,
      })
      .await,
      Err(format!("run `{}` is not queued", first.id)),
    );
  }

  #[tokio::test]
  async fn edit() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let first = thread.send("wait").await;

    let second = thread.send("foo").await;

    first.starts().await;

    let path = fixture.repository.join("baz");

    std::fs::write(&path, "qux").unwrap();

    let edit = |text: &str, attachments: Vec<Attachment>| {
      orchestrator.execute(
        None,
        Command::EditRun {
          attachments,
          run: second.id,
          text: text.parse().unwrap(),
        },
      )
    };

    assert_eq!(
      edit(" ", Vec::new()).await.unwrap_err().to_string(),
      "prompt is empty",
    );

    edit("link", vec![path.as_str().parse().unwrap()])
      .await
      .unwrap();

    orchestrator.stop(first.id).await.unwrap();

    first.cancelled().await;

    assert_eq!(
      orchestrator
        .start(first.session(), second.id, "foo", Vec::new())
        .unwrap(),
      Start::Started,
    );

    assert_eq!(
      edit("bar", Vec::new()).await.unwrap_err().to_string(),
      format!("run `{}` is not queued", second.id),
    );

    second.says(&format!("file://{path}")).await;
  }

  #[tokio::test]
  async fn force_stop() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let first = thread.send("stuck").await;

    let second = thread.send("bar").await;

    first.says("stuck").await;

    orchestrator.stop(first.id).await.unwrap();

    orchestrator.end_session(first.session()).await.unwrap();

    first.fails("session ended").await;

    second.is(&RunState::Queued);

    assert!(thread.thread().paused());

    orchestrator
      .resume(CommandId::generate(), thread.id)
      .unwrap();

    second.completes().await;
  }

  #[tokio::test]
  async fn limit() {
    let mut fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let resume = |when| {
      orchestrator
        .resume_limited(CommandId::generate(), thread.id, when)
        .map_err(|error| error.to_string())
    };

    let unlimited = || {
      Err::<(), String>(format!(
        "thread `{}` is not at a usage limit",
        thread.id,
      ))
    };

    let limits = async |prompt: &str, resets| {
      let wait = thread.send("wait").await;

      let limited = thread.send(prompt).await;

      let held = thread.send("bar").await;

      wait.starts().await;

      wait.cancel().await;

      limited.limits("foo", resets).await;

      held.is(&RunState::Queued);

      assert_eq!(thread.thread().queue(), QueueState::Paused);

      held
    };

    assert_eq!(resume(ResumeWhen::Now), unlimited());

    let held = limits("limit", None).await;

    assert_eq!(
      resume(ResumeWhen::AtReset),
      Err(format!(
        "usage limit of thread `{}` has no reset time",
        thread.id,
      )),
    );

    resume(ResumeWhen::Now).unwrap();

    held.completes().await;

    let at = "2100-01-01T00:00:00Z".parse::<Timestamp>().unwrap();

    let held = limits("limit 2100-01-01T00:00:00Z", Some(at)).await;

    assert_eq!(
      resume(ResumeWhen::Never),
      Err(format!(
        "thread `{}` is not set to resume at a reset",
        thread.id,
      )),
    );

    resume(ResumeWhen::AtReset).unwrap();

    resume(ResumeWhen::Never).unwrap();

    assert_eq!(thread.thread().queue(), QueueState::Paused);

    resume(ResumeWhen::AtReset).unwrap();

    orchestrator.tick(at - Duration::from_millis(1));

    assert_eq!(thread.thread().queue(), QueueState::Resuming { at });

    orchestrator.tick(at);

    held.completes().await;

    assert_eq!(thread.thread().queue(), QueueState::Flowing);

    assert_eq!(
      fixture
        .state()
        .runs_of(thread.id)
        .map(|(_, run)| run.prompt.clone())
        .collect::<Vec<String>>(),
      [
        "wait",
        "limit",
        "Continue where you left off.",
        "bar",
        "wait",
        "limit 2100-01-01T00:00:00Z",
        "Continue where you left off.",
        "bar",
      ],
    );

    assert_eq!(resume(ResumeWhen::Now), unlimited());

    thread
      .send("limit 2100-01-01T00:00:00Z")
      .await
      .limits("foo", Some(at))
      .await;

    assert_eq!(thread.thread().queue(), QueueState::Flowing);

    resume(ResumeWhen::AtReset).unwrap();

    resume(ResumeWhen::Never).unwrap();

    assert_eq!(thread.thread().queue(), QueueState::Flowing);

    let held = limits("limit 2100-01-01T00:00:00Z", Some(at)).await;

    resume(ResumeWhen::AtReset).unwrap();

    let sent = thread.send("baz").await;

    held.completes().await;

    sent.completes().await;

    orchestrator.tick(at);

    assert_eq!(fixture.state().last_run(thread.id).unwrap().0, sent.id);

    let at = "1970-01-01T00:00:01Z".parse::<Timestamp>().unwrap();

    let limited = thread.send("limit 1970-01-01T00:00:01Z").await;

    limited.limits("foo", Some(at)).await;

    let (thread, limited) = (thread.id, limited.id);

    let database = fixture.data.join("mikage.redb");

    let stopped = fixture.data.join("stopped.redb");

    std::fs::copy(&database, &stopped).unwrap();

    Store::open(&stopped)
      .unwrap()
      .commit(
        at,
        Commit::new().event(Event::QueueResuming { at, thread }),
        &fixture.state(),
      )
      .unwrap();

    std::fs::rename(stopped, database).unwrap();

    fixture.restart(
      Fake::acp(),
      vec![Fixture::harness("foo", &[])],
      Timing::default(),
    );

    let state = fixture
      .wait(|state| state.last_run(thread).unwrap().0 != limited)
      .await;

    let (resumed, run) = state.last_run(thread).unwrap();

    assert_eq!(run.prompt, "Continue where you left off.");

    fixture.run(resumed).completes().await;
  }

  #[tokio::test]
  async fn stop() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let stop = async |run: RunHandle<'_>| {
      run.starts().await;

      orchestrator.stop(run.id).await.unwrap();

      let paused = thread.thread().paused();

      run.cancelled().await;

      paused
    };

    let resume = || orchestrator.resume(CommandId::generate(), thread.id);

    let first = thread.send("wait").await;

    let second = thread.send("bar").await;

    assert!(stop(first).await);

    second.is(&RunState::Queued);

    resume().unwrap();

    second.completes().await;

    assert!(!thread.thread().paused());

    let third = thread.send("wait").await;

    let fourth = thread.send("bar").await;

    assert!(stop(third).await);

    thread.send("bar").await.completes().await;

    fourth.is(&COMPLETED);

    assert!(!thread.thread().paused());

    let fifth = thread.send("wait").await;

    assert!(!stop(fifth).await);

    assert_eq!(
      orchestrator.stop(fifth.id).await.unwrap_err().to_string(),
      format!("run `{}` is not running", fifth.id),
    );

    assert_eq!(
      resume().unwrap_err().to_string(),
      format!("thread `{}` queue is not paused", thread.id),
    );
  }

  #[tokio::test]
  async fn steer() {
    let fixture = Fixture::open(
      mikage_provider_pi::fake::Fake::pi(),
      vec![Harness {
        driver: DriverKind::Pi,
        program: mikage_provider_pi::fake::Fake::PROGRAM.into(),
        text: None,
        ..Fixture::harness("foo", &[])
      }],
      Timing::default(),
    );

    let thread = fixture.start().await;

    let first = thread.send("wait").await;

    let second = thread.send("bar").await;

    first.starts().await;

    let third = thread.prompt("wait").interrupt().send().await;

    third.starts().await;

    first.is(&COMPLETED);

    second.is(&RunState::Queued);

    assert_eq!(
      [first, second].map(|run| run.run().transcript),
      [
        vec![Item::Message {
          text: "wait".into(),
        }]
        .into(),
        Transcript::default(),
      ],
    );

    let fourth = thread.prompt("hold").interrupt().send().await;

    assert_eq!(
      fixture
        .orchestrator
        .execute(
          None,
          Command::EditRun {
            attachments: Vec::new(),
            run: fourth.id,
            text: "foo".parse().unwrap(),
          },
        )
        .await
        .unwrap_err()
        .to_string(),
      format!("run `{}` is steering the running run", fourth.id),
    );

    fourth.cancel().await;

    third.cancel().await;

    second.completes().await;

    third.is(&CANCELLED);

    let fifth = thread.send("wait").await;

    let sixth = thread.send("bar").await;

    fifth.starts().await;

    fixture
      .orchestrator
      .execute(None, Command::SteerRun { run: sixth.id })
      .await
      .unwrap();

    sixth.completes().await;

    fifth.is(&COMPLETED);
  }

  #[test]
  fn history() {
    let project = ProjectId::generate();

    let thread = ThreadId::generate();

    let session = SessionId::generate();

    let mut state = State::default();

    assert_eq!(Orchestrator::history(&state, thread, None), None);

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
        since: None,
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
        fresh: false,
        id: RunId::generate(),
        origin: Origin::User,
        prompt: "bob".into(),
        steer: false,
        thread,
      })
      .unwrap();

    assert_eq!(
      Orchestrator::history(&state, thread, None).unwrap(),
      "This conversation continues from an earlier session that could not \
       be resumed. The conversation so far:\n\nUser: foo\n\nAssistant: \
       bar\n\nUser: baz\n\nAssistant: qux\n\nContinue from here.",
    );
  }

  #[tokio::test]
  async fn fresh() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let handoff = |turns: &str| {
      format!(
        "This conversation continues from an earlier session that could not \
         be resumed. The conversation so far:\n\n{turns}\n\nContinue from \
         here. echo",
      )
    };

    let said = async |run: RunHandle<'_>, expected: &str| {
      assert_eq!(
        run.completes().await.transcript,
        vec![Item::Message {
          text: expected.into(),
        }]
        .into(),
      );
    };

    let first = thread.send("wake hold").await;

    first.completes().await;

    fixture.wait(|state| state.jobs(thread.id).is_some()).await;

    let fresh = thread.prompt("echo").fresh().send().await;

    said(fresh, "echo").await;

    let state = fixture.state();

    assert_eq!(state.jobs(thread.id), None);

    assert_eq!(
      state.sessions()[&first.session()].state,
      SessionState::Ended
    );

    let second = thread.send("echo").await;

    said(second, "echo").await;

    assert_eq!(second.session(), fresh.session());

    orchestrator.end_session(second.session()).await.unwrap();

    let third = thread.send("echo").await;

    let since = "User: echo\n\nAssistant: echo";

    said(third, &handoff(&format!("{since}\n\n{since}"))).await;

    orchestrator
      .rewind(CommandId::generate(), second.id, false)
      .await
      .unwrap();

    said(thread.send("echo").await, &handoff(since)).await;

    let fork = orchestrator
      .fork_thread(CommandId::generate(), thread.id, Some(fresh.id))
      .await
      .unwrap();

    let fork = fixture.handle(fork).send("echo").await;

    said(fork, &handoff(since)).await;

    orchestrator
      .rewind(CommandId::generate(), fresh.id, false)
      .await
      .unwrap();

    said(
      thread.send("echo").await,
      &handoff("User: wake hold\n\nAssistant: bar"),
    )
    .await;
  }

  #[tokio::test]
  async fn fresh_failed() {
    let fixture = Fixture::default();

    let thread = fixture.start().await;

    thread.send("foo").await.completes().await;

    let failed = thread.prompt("crash").fresh().send().await;

    failed.fails("session ended").await;

    let retried = thread.prompt("echo").fresh().send().await;

    assert_eq!(
      retried.completes().await.transcript,
      vec![Item::Message {
        text: "echo".into(),
      }]
      .into(),
    );
  }

  #[tokio::test]
  async fn fresh_limited() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let at = "2100-01-01T00:00:00Z".parse::<Timestamp>().unwrap();

    let limit = "limit 2100-01-01T00:00:00Z";

    let resume = |when| {
      orchestrator
        .resume_limited(CommandId::generate(), thread.id, when)
        .unwrap();
    };

    let wait = thread.send("wait").await;

    let limited = thread.send(limit).await;

    let held = thread.prompt("echo").fresh().send().await;

    wait.starts().await;

    wait.cancel().await;

    limited.limits("foo", Some(at)).await;

    resume(ResumeWhen::AtReset);

    orchestrator.tick(at);

    held.completes().await;

    let limited = thread.prompt(limit).fresh().send().await;

    limited.limits("foo", Some(at)).await;

    resume(ResumeWhen::Now);

    fixture.wait(|state| !state.active(thread.id)).await;

    thread.send(limit).await.limits("foo", Some(at)).await;

    resume(ResumeWhen::AtReset);

    thread.prompt("echo").fresh().send().await.completes().await;

    orchestrator.tick(at);

    let state = fixture.state();

    let mut sessions = Vec::new();

    let runs = state
      .runs_of(thread.id)
      .map(|(_, run)| {
        if sessions.last() != Some(&run.session) {
          sessions.push(run.session);
        }

        (run.prompt.as_str(), sessions.len())
      })
      .collect::<Vec<(&str, usize)>>();

    let resumed = "Continue where you left off.";

    assert_eq!(
      runs,
      [
        ("wait", 1),
        (limit, 1),
        (resumed, 1),
        ("echo", 2),
        (limit, 3),
        (resumed, 3),
        (limit, 3),
        ("echo", 4),
      ],
    );
  }

  #[tokio::test]
  async fn fresh_queued() {
    let harness = Fixture::harness(
      "foo",
      &[(
        "FAKE_AGENT_INITIALIZE",
        r#"{"protocolVersion":1,"agentCapabilities":{"loadSession":true}}"#,
      )],
    );

    let mut fixture = Fixture::with_harnesses(vec![harness.clone()]);

    let native = |run: RunHandle<'_>, state: &State| {
      state.sessions()[&run.session()].native.clone()
    };

    let thread = fixture.start().await;

    let first = thread.send("wait").await;

    first.starts().await;

    let withdrawn = thread.prompt("echo").fresh().send().await;

    first.is(&RunState::Running);

    withdrawn.cancel().await;

    let second = thread.prompt("foo").interrupt().send().await;

    first.cancelled().await;

    second.completes().await;

    assert_eq!(second.session(), first.session());

    let orchestrator = &fixture.orchestrator;

    orchestrator.end_session(second.session()).await.unwrap();

    let blank = SessionId::generate();

    for event in [
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: "foo".parse().unwrap(),
        id: blank,
        native: Some("bar".into()),
        since: Some(withdrawn.id),
        thread: thread.id,
      },
      Event::SessionEnded { id: blank },
    ] {
      orchestrator.log().append(event).unwrap();
    }

    let third = thread.send("foo").await;

    third.completes().await;

    let state = fixture.state();

    assert_ne!(third.session(), first.session());

    assert_eq!(native(third, &state), native(first, &state));

    let running = thread.send("wait").await;

    running.starts().await;

    let queued = thread.prompt("echo").fresh().send().await;

    let (first, running, queued) = (first.id, running.id, queued.id);

    fixture.restart(Fake::acp(), vec![harness], Timing::default());

    let queued = fixture.run(queued);

    assert_eq!(
      queued.completes().await.transcript,
      vec![Item::Message {
        text: "echo".into(),
      }]
      .into(),
    );

    fixture.run(running).fails("server restarted").await;

    let state = fixture.state();

    assert_ne!(native(queued, &state), native(fixture.run(first), &state),);
  }

  #[tokio::test]
  async fn harness_locked() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.thread().await;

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
          SendMode::Queue,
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

    let run = fixture.start().await.send("expire").await;

    run.completes().await;

    assert_eq!(
      fixture
        .state()
        .approvals()
        .values()
        .map(|approval| (approval.run, approval.state.clone()))
        .collect::<Vec<(Option<RunId>, ApprovalState)>>(),
      [(
        Some(run.id),
        ApprovalState::Expired {
          reason: "turn ended".into(),
        },
      )],
    );
  }

  #[tokio::test]
  async fn title() {
    let fixture = Fixture::default();

    let project = fixture.project().await;

    let send = async |title: &str, prompt: &str| {
      let thread = fixture.create(project, title).await;

      thread.send(prompt).await;

      thread
    };

    let configure = |value| {
      fixture
        .orchestrator
        .0
        .harnesses
        .configure(vec![Change {
          key: SettingKey::Titles,
          scope: Scope::Global,
          value,
        }])
        .unwrap();
    };

    let failed = fixture.create(project, "fail").await;

    failed
      .send("fail")
      .await
      .fails("agent returned error for `session/prompt`: foo")
      .await;

    let explicit = send("foo", "bar").await;

    configure(Some(SettingValue::Bool(false)));

    let off = send("baz", "baz").await;

    configure(None);

    let titled = send("wait", "wait").await;

    fixture
      .wait(|state| state.threads()[&titled.id].title == "Foo bar")
      .await;

    assert_eq!(
      [failed, explicit, off].map(|thread| thread.thread().title),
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

    let recorder = Arc::new(Recorder::default());

    let fixture = Fixture::setup().tools(recorder.clone()).open();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.thread().await;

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

    let run = fixture.start().await.send("commands").await;

    run.completes().await;

    assert_eq!(
      fixture.state().sessions()[&run.session()].commands,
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

    let run = fixture.start().await.send("usage 0.5").await;

    run.completes().await;

    assert_eq!(
      fixture
        .state()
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
        run.id,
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

    fixture.start().await.send("quota").await.completes().await;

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
      fixture
        .state()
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

    let thread = fixture.thread().await;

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
        Placement::Worktree { base: None },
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

    let thread = fixture.thread().await;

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
          .configure(thread, "foo".into(), "foo".into())
          .await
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

    let thread = fixture.start().await;

    let run = thread.send("crash").await;

    let queued = thread.send("baz").await;

    assert_eq!(
      run.fails("session ended").await.transcript,
      vec![Item::Message { text: "bar".into() }].into(),
    );

    assert_eq!(
      fixture.state().sessions()[&run.session()].state,
      SessionState::Ended,
    );

    queued.completes().await;
  }

  #[tokio::test]
  async fn reprobe() {
    let fixture = Fixture::default();

    let harness = "foo".parse::<HarnessName>().unwrap();

    fixture
      .orchestrator
      .log()
      .append(Event::HarnessProbed {
        harness: harness.clone(),
        probe: Probe::new(ProbeStatus::Unauthenticated),
      })
      .unwrap();

    fixture.start().await.send("foo").await.completes().await;

    fixture
      .wait(|state| state.harnesses()[&harness].status == ProbeStatus::Ready)
      .await;
  }

  #[tokio::test]
  async fn resume() {
    let fixture = Fixture::with_harnesses(vec![Fixture::harness(
      "foo",
      &[(
        "FAKE_AGENT_INITIALIZE",
        r#"{"protocolVersion":1,"agentCapabilities":{"loadSession":true}}"#,
      )],
    )]);

    let orchestrator = &fixture.orchestrator;

    let [thread, other] = [fixture.start().await, fixture.start().await];

    let harness = "foo".parse::<HarnessName>().unwrap();

    let start = |thread: ThreadHandle<'_>| {
      orchestrator.start_session(thread.id, &harness)
    };

    let used = async |text: &str| {
      let run = thread.send(text).await;

      run.completes().await;

      let state = fixture.state();

      let entry = state.usage().last().unwrap();

      assert_eq!(entry.run, run.id);

      entry.usage.cost.clone()
    };

    let cost = |amount| {
      Some(Cost {
        amount,
        currency: "USD".into(),
      })
    };

    let first = start(thread).await.unwrap();

    assert_eq!(used("usage 0.5").await, cost(0.5));

    assert_eq!(used("usage 0.75").await, cost(0.25));

    orchestrator.end_session(first).await.unwrap();

    assert_eq!(used("usage 1").await, cost(0.25));

    let resumed = orchestrator.live(thread.id).unwrap();

    orchestrator.end_session(resumed).await.unwrap();

    let other = start(other).await.unwrap();

    let second = start(thread).await.unwrap();

    let state = fixture.state();

    let native = |session| state.sessions()[&session].native.clone();

    assert_eq!(native(second), native(first));

    assert_ne!(native(other), native(first));
  }

  #[tokio::test]
  async fn replay() {
    let fixture = Fixture::default();

    fixture.start().await.send("foo").await.completes().await;

    let (live, replayed) = fixture.orchestrator.log().replay();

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

    let project = fixture.project().await;

    std::fs::remove_dir_all(&fixture.repository).unwrap();

    let command = CommandId::generate();

    let thread = orchestrator
      .create_thread(
        command,
        project,
        "foo",
        Placement::Worktree { base: None },
      )
      .await
      .unwrap();

    fixture
      .handle(thread)
      .becomes(WorktreeState::Failed {
        message: format!(
          "failed to open git repository: \"{0}\" does not appear to be a git \
           repository: Could not retrieve metadata of \"{0}\": No such file \
           or directory (os error 2)",
          fixture.repository,
        ),
      })
      .await;

    assert_eq!(
      orchestrator.log().store().attempts(command).unwrap(),
      [Timing::ATTEMPTS - 1],
    );
  }

  #[tokio::test]
  async fn stream_flushes_new_items() {
    let fixture = Fixture::new(Timing {
      flush: Duration::from_hours(1),
      ..Timing::default()
    });

    let thread = fixture.start().await;

    thread.send("foo").await;

    assert_eq!(
      thread.send("wait").await.says("wait").await.transcript,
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

    let thread = fixture.start().await;

    thread.send("foo").await;

    let run = thread.send("wait").await;

    run.says("wait").await;

    for (id, text) in [(RunId::generate(), "bar"), (run.id, "foo")] {
      fixture.orchestrator.stream(
        run.session(),
        id,
        AgentEvent::MessageChunk { text: text.into() },
      );
    }

    assert_eq!(
      run.says("waitfoo").await.transcript,
      vec![Item::Message {
        text: "waitfoo".into(),
      }]
      .into(),
    );
  }

  #[tokio::test]
  async fn generator() {
    let fixture = Fixture::default();

    let thread = fixture.start().await;

    thread.send("foo").await.completes().await;

    let thread = Thread {
      harness: Some("bar".parse().unwrap()),
      ..thread.thread()
    };

    assert_eq!(
      fixture
        .orchestrator
        .0
        .harnesses
        .generator(fixture.state().settings(), &thread)
        .unwrap()
        .name,
      thread.harness.unwrap(),
    );
  }

  #[tokio::test]
  async fn setup_breaks_worktree() {
    let fixture = Fixture::default();

    let thread = fixture.start().await;

    let checkout = thread.checkout().await;

    checkout
      .write("mikage.toml", r#"setup = ["rm .git"]"#)
      .commit("foo");

    let worktree = checkout.path();

    std::fs::remove_dir_all(worktree).unwrap();

    let cleanup = CleanupId::generate();

    fixture
      .orchestrator
      .log()
      .commit(|_| {
        Ok(Commit::new().events([
          Event::CleanupStarted {
            entries: Vec::new(),
            id: cleanup,
            threads: vec![thread.id],
          },
          Event::WorktreeCleaned {
            cleanup,
            entry: CleanupEntry {
              outcome: CleanupOutcome::Removed { bytes: 0 },
              path: worktree.into(),
              thread: thread.id,
            },
          },
        ]))
      })
      .unwrap();

    let message = format!(
      "failed to open git repository: \"{worktree}\" does not appear to be a \
       git repository: Missing HEAD at \".git/HEAD\"",
    );

    thread
      .send("foo")
      .await
      .fails(&format!(
        "worktree for thread `{}` failed: {message}",
        thread.id
      ))
      .await;

    thread.becomes(WorktreeState::Failed { message }).await;
  }

  #[tokio::test]
  async fn setup_cancel() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let repository = Checkout::new(&fixture.repository);

    let blocked = "echo bar; test -e $MIKAGE_ROOT/baz || sleep 60";

    repository
      .write(
        "mikage.toml",
        &format!(r#"setup = ["echo foo", "{blocked}"]"#),
      )
      .commit("foo");

    let project = fixture.project().await;

    let mut notices = orchestrator.subscribe(0).unwrap().notices;

    let thread = fixture.create(project, "foo").await;

    let stages = || {
      thread
        .thread()
        .setup
        .stages
        .into_iter()
        .map(|stage| (stage.kind, stage.status))
        .collect::<Vec<(StageKind, StageStatus)>>()
    };

    let expected = |status: StageStatus| {
      vec![
        (StageKind::Checkout, StageStatus::Done),
        (
          StageKind::Command {
            command: "echo foo".into(),
          },
          StageStatus::Done,
        ),
        (
          StageKind::Command {
            command: blocked.into(),
          },
          status,
        ),
      ]
    };

    let cancel = || {
      orchestrator.execute(None, Command::CancelWorktree { thread: thread.id })
    };

    let mut tails = Vec::new();

    while tails.len() < 2 {
      let notice = tokio::time::timeout(Fixture::DEADLINE, notices.recv())
        .await
        .unwrap()
        .unwrap();

      if let Notice::SetupTail(tail) = notice {
        tails.push(tail);
      }
    }

    let tail = |line: &str| SetupTail {
      lines: vec![line.into()],
      thread: thread.id,
    };

    assert_eq!(tails, [tail("foo"), tail("bar")]);

    assert_eq!(orchestrator.subscribe(0).unwrap().setups, [tail("bar")]);

    assert_eq!(stages(), expected(StageStatus::Running));

    assert_eq!(cancel().await.unwrap(), Response::Done);

    thread.becomes(WorktreeState::Cancelled).await;

    drained(&fixture).await;

    assert_eq!(orchestrator.subscribe(0).unwrap().setups, []);

    assert_eq!(stages(), expected(StageStatus::Cancelled));

    assert_eq!(
      cancel().await.unwrap_err().to_string(),
      format!("thread `{}` has no worktree being added", thread.id),
    );

    let late = ThreadId::generate();

    let worktree = orchestrator.0.worktrees.path(late);

    orchestrator
      .log()
      .commit(|_| {
        Ok(
          Commit::new()
            .effect(
              Effect::AddWorktree {
                request: WorktreeRequest::default(),
                thread: late,
              }
              .enqueue(CommandId::generate()),
            )
            .events([
              Event::ThreadCreated {
                id: late,
                parent: None,
                pending: true,
                project,
                title: "bar".into(),
                worktree: worktree.clone(),
              },
              Event::WorktreeCancelled { thread: late },
            ]),
        )
      })
      .unwrap();

    drained(&fixture).await;

    assert!(!worktree.exists());

    let retried = thread.send("foo").await;

    fixture
      .wait(|_| stages() == expected(StageStatus::Running)[1..])
      .await;

    retried.is(&RunState::Queued);

    assert_eq!(cancel().await.unwrap(), Response::Done);

    retried
      .fails(&format!(
        "worktree for thread `{}` failed: setup was cancelled",
        thread.id,
      ))
      .await;

    assert_eq!(fixture.state().progress(thread.id), Progress::Stopped);

    repository.write("baz", "");

    thread.send("foo").await.completes().await;

    assert_eq!(stages(), expected(StageStatus::Done)[1..]);
  }

  #[tokio::test]
  async fn logs() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let harness = "foo".parse::<HarnessName>().unwrap();

    let start = async || {
      orchestrator
        .start_session(fixture.thread().await, &harness)
        .await
        .unwrap()
    };

    let (running, ended) = (start().await, start().await);

    orchestrator.end_session(ended).await.unwrap();

    let unknown = SessionId::generate();

    let directory = fixture.data.join("logs");

    let path = |name: &str| directory.join(name);

    let names = [
      format!("{running}.log"),
      format!("{ended}.log"),
      format!("{ended}.ts"),
      format!("{unknown}.log"),
      "foo.log".into(),
    ];

    for name in &names {
      std::fs::write(path(name), "foo").unwrap();
    }

    for name in &names[..3] {
      std::fs::File::options()
        .write(true)
        .open(path(name))
        .unwrap()
        .set_modified(SystemTime::UNIX_EPOCH)
        .unwrap();
    }

    let now = orchestrator.log().read().sessions()[&ended].ended.unwrap();

    let found = |days: u64| {
      OldLog::find(
        &orchestrator.log().read(),
        &fixture.data,
        now + Duration::from_hours(days * 24),
      )
      .unwrap()
    };

    let mut old = names[1..4]
      .iter()
      .map(|name| OldLog {
        bytes: 3,
        path: path(name),
      })
      .collect::<Vec<OldLog>>();

    old.sort_by(|a, b| a.path.cmp(&b.path));

    assert_eq!(found(29), []);

    assert_eq!(found(31), old);

    let set = |value: SettingValue| {
      orchestrator
        .log()
        .append(Event::SettingChanged {
          key: SettingKey::DeleteLogs,
          scope: Scope::Global,
          value: Some(value),
        })
        .unwrap();
    };

    set("off".into());

    assert_eq!(found(31), []);

    set(SettingValue::Integer(1));

    orchestrator.tidy(now + Duration::from_hours(2 * 24));

    let mut left = directory
      .read_dir_utf8()
      .unwrap()
      .map(|entry| entry.unwrap().file_name().to_owned())
      .filter(|name| names.contains(name))
      .collect::<Vec<String>>();

    left.sort();

    assert_eq!(left, [names[0].clone(), names[4].clone()]);

    let log = fixture.data.join("foo");

    std::fs::write(&log, "foo").unwrap();

    assert!(!Orchestrator::rotate(&log, 3).unwrap());

    assert!(Orchestrator::rotate(&log, 2).unwrap());

    assert_eq!(
      [&log, &fixture.data.join("foo.1")]
        .map(|path| std::fs::read_to_string(path).unwrap()),
      ["", "oo"],
    );
  }

  #[tokio::test]
  async fn remove_waits_for_setup() {
    let fixture = Fixture::default();

    let worktrees = &fixture.orchestrator.0.worktrees;

    let thread = fixture.start().await;

    let checkout = thread.checkout().await;

    let worktree = checkout.path();

    let repository = Repository::open(&fixture.repository).await.unwrap();

    let reserved = worktrees.reserve(worktree).await;

    let mut removal =
      std::pin::pin!(worktrees.remove(&repository, thread.id, worktree));

    tokio::select! {
      biased;
      _ = &mut removal => panic!("removed a reserved worktree"),
      () = std::future::ready(()) => {}
    }

    assert!(!worktrees.leased(worktree));

    drop(reserved);

    removal.await.unwrap();

    assert!(!worktree.exists());
  }

  #[tokio::test]
  async fn setup_of_a_shared_worktree() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let mut gate = Gate::new(&fixture.repository.join("bar"));

    let parent = fixture.start().await;

    parent.send("foo").await.completes().await;

    parent
      .checkout()
      .await
      .write(
        "mikage.toml",
        r#"setup = ["echo foo >> $MIKAGE_ROOT/baz; read line < $MIKAGE_ROOT/bar"]"#,
      )
      .commit("foo");

    let (_, child, run) = parent.delegate("bar").await.unwrap();

    run.completes().await;

    child.close().await;

    parent.close().await;

    let reopen = |thread: ThreadHandle<'_>| {
      orchestrator
        .reopen_thread(CommandId::generate(), thread.id)
        .unwrap();
    };

    reopen(parent);

    fixture
      .wait(|state| {
        matches!(
          state.threads()[&parent.id].worktree_state,
          WorktreeState::Setup { command: Some(_) },
        )
      })
      .await;

    reopen(child);

    gate.open();

    parent.becomes(WorktreeState::Ready).await;

    child.becomes(WorktreeState::Ready).await;

    assert_eq!(
      std::fs::read_to_string(fixture.repository.join("baz")).unwrap(),
      "foo\n",
    );
  }

  #[tokio::test]
  async fn setup_runs_again() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let checkout = thread.checkout().await;

    checkout.write("mikage.toml", r#"setup = ["echo foo >> bar"]"#);

    let add = async |command: Option<&str>| {
      let add = Effect::AddWorktree {
        request: WorktreeRequest::default(),
        thread: thread.id,
      };

      orchestrator
        .log()
        .commit(|_| {
          Ok(
            Commit::new()
              .effect(add.enqueue(CommandId::generate()))
              .event(Event::ThreadClosed { id: thread.id })
              .event(Event::ThreadReopened { id: thread.id })
              .events(command.map(|command| Event::WorktreeSetup {
                command: command.into(),
                thread: thread.id,
              })),
          )
        })
        .unwrap();

      thread.checkout().await;

      std::fs::read_to_string(checkout.path().join("bar")).ok()
    };

    assert_eq!(add(None).await, None);

    assert_eq!(add(Some("foo")).await, Some("foo\n".into()));
  }

  #[tokio::test]
  async fn wait_task() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let parent = fixture.start().await;

    parent.send("foo").await.completes().await;

    let (waiting, _, _) = parent.delegate("wait").await.unwrap();

    assert!(
      !orchestrator
        .wait_task(waiting, Duration::ZERO)
        .await
        .unwrap()
    );

    let (done, _, _) = parent.delegate("foo").await.unwrap();

    let (finished, expired) = tokio::join!(
      orchestrator.wait_task(done, Duration::from_secs(5)),
      orchestrator.wait_task(done, Duration::ZERO),
    );

    assert!(finished.unwrap());

    assert!(!expired.unwrap());

    assert_eq!(*orchestrator.0.waiting.lock().unwrap(), []);

    assert_eq!(
      fixture.state().tasks()[&done].delivery(),
      Some(Delivery::Acknowledged),
    );
  }

  #[tokio::test]
  async fn wait_task_after_turn() {
    let fixture = Fixture::default();

    let parent = fixture.start().await;

    let turn = parent.send("wait").await;

    turn.starts().await;

    let (task, _, run) = parent.delegate("wait").await.unwrap();

    let (finished, ()) = tokio::join!(
      fixture.orchestrator.wait_task(task, Duration::from_secs(5)),
      async {
        for run in [turn, run] {
          run.starts().await;

          run.cancel().await;

          run.cancelled().await;
        }
      },
    );

    assert!(!finished.unwrap());

    fixture
      .wait(|state| state.tasks()[&task].wake().is_some())
      .await;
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

    fn copy(from: &Utf8Path, to: &Utf8Path) {
      std::fs::create_dir_all(to).unwrap();

      for entry in from.read_dir_utf8().unwrap() {
        let entry = entry.unwrap();

        let to = to.join(entry.file_name());

        if entry.file_type().unwrap().is_dir() {
          copy(entry.path(), &to);
        } else {
          std::fs::copy(entry.path(), to).unwrap();
        }
      }
    }

    let open = |data: &Utf8Path| {
      let orchestrator = Orchestrator::open(
        data,
        Fake::acp(),
        Vec::new(),
        Timing {
          poll: Duration::from_millis(10),
          ..Timing::default()
        },
      )
      .unwrap();

      orchestrator.serve(None);

      orchestrator
    };

    let dir = TempDir::new().unwrap();

    let root =
      Utf8PathBuf::try_from(dir.path().canonicalize().unwrap()).unwrap();

    let (data, repository) = (root.join("data"), root.join("repository"));

    let saved = [&data, &repository]
      .map(|path| (root.join("saved").join(path.file_name().unwrap()), path));

    Checkout::init(&repository)
      .write(".git/info/exclude", "baz")
      .write("mikage.toml", "setup = [\"touch baz\"]")
      .commit("foo");

    let thread = block_on(async {
      let orchestrator = open(&data);

      let project = orchestrator.open_project(&repository).await.unwrap();

      let thread = orchestrator
        .create_thread(
          CommandId::generate(),
          project,
          "foo",
          Placement::Worktree { base: None },
        )
        .await
        .unwrap();

      orchestrator
        .state()
        .wait_for(|state| {
          state.threads()[&thread].worktree_state == WorktreeState::Ready
        })
        .await
        .unwrap();

      thread
    });

    for (saved, path) in &saved {
      copy(path, saved);
    }

    let writes = (0..u64::from(u8::MAX))
      .find(|writes| {
        for (saved, path) in &saved {
          std::fs::remove_dir_all(path).unwrap();

          copy(saved, path);
        }

        let finished = block_on(async {
          let orchestrator = open(&data);

          orchestrator
            .log()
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
            _ = orchestrator.failed() => false,
            () = finish => true,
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

        let current = &state.threads()[&thread];

        if current.is_open() {
          assert_eq!(
            current.worktree.join("baz").exists(),
            current.worktree_state == WorktreeState::Ready,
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
          .log()
          .append(Event::SettingChanged {
            key: SettingKey::DeleteUnchanged,
            scope: Scope::Global,
            value: Some(SettingKey::DeleteUnchanged.value("true")),
          })
          .unwrap();

        orchestrator.archive_thread(thread, true).unwrap();

        orchestrator
          .0
          .worktrees
          .clean(CommandId::generate())
          .await
          .unwrap();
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
        let worktree = orchestrator.log().thread(thread).unwrap().worktree;

        Checkout::new(&worktree).write("foo", "bar");

        orchestrator
          .commit_changes(
            CommandId::generate(),
            thread,
            None,
            None,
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

        let checkout = Checkout::new(worktree);

        assert_eq!(
          *commit,
          (checkout.git(&["log", "--format=%s"]) == "bar\nfoo").then(|| {
            CommitState::Committed {
              commit: checkout.git(&["rev-parse", "HEAD"]),
              pushed: false,
            }
          }),
        );
      },
    );
  }

  #[tokio::test]
  async fn keep_awake() {
    let fixture = Fixture::default();

    let (holds, mut held) = mpsc::unbounded_channel();

    fixture.orchestrator.keep_awake(move || {
      let (guard, released) = oneshot::channel::<()>();

      holds.send(released).unwrap();

      Ok(Process::memory(Stderr::Null, |_, _, _| async move {
        let _guard = guard;
        std::future::pending().await
      }))
    });

    let configure = async |value: bool| {
      fixture
        .orchestrator
        .execute(
          None,
          Command::ConfigureSettings {
            changes: vec![Change {
              key: SettingKey::KeepAwake,
              scope: Scope::Global,
              value: Some(SettingValue::Bool(value)),
            }],
          },
        )
        .await
        .unwrap();
    };

    let [foo, bar] = [fixture.start().await, fixture.start().await];

    assert!(held.is_empty());

    let foo = foo.send("wait").await;

    let first = held.recv().await.unwrap();

    let bar = bar.send("wait").await;

    bar.says("wait").await;

    foo.cancel().await;

    foo.cancelled().await;

    configure(false).await;

    first.await.unwrap_err();

    assert!(held.is_empty());

    configure(true).await;

    let second = held.recv().await.unwrap();

    bar.cancel().await;

    second.await.unwrap_err();

    assert!(held.is_empty());
  }

  #[tokio::test]
  async fn lease() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    thread.send("wake hold").await.completes().await;

    orchestrator
      .configure(thread.id, "foo".into(), "baz".into())
      .await
      .unwrap();

    let woken = fixture
      .wait(|state| state.running(thread.id).is_some())
      .await
      .running(thread.id)
      .map(|(id, _)| id)
      .unwrap();

    tokio::select! {
      biased;
      _ = orchestrator.0.worktrees.lease(thread.id) => {
        panic!("leased a running worktree")
      }
      () = std::future::ready(()) => {}
    }

    let start = || {
      orchestrator
        .start(
          orchestrator.live(thread.id).unwrap(),
          RunId::generate(),
          "foo",
          Vec::new(),
        )
        .unwrap()
    };

    assert_eq!(start(), Start::Busy);

    fixture.run(woken).cancel().await;

    let lease = orchestrator.0.worktrees.lease(thread.id).await.unwrap();

    assert_eq!(start(), Start::Leased(lease.path().into()));

    let run = thread.send("foo").await;

    drop(lease);

    run.completes().await;
  }

  #[tokio::test]
  async fn leftovers() {
    let fixture = Fixture::default();

    let thread = fixture.start().await;

    thread.send("echo").await.completes().await;

    let checkout = thread.checkout().await;

    let worktree = checkout.path();

    std::fs::remove_file(worktree.join(".git")).unwrap();

    checkout.write("foo", "");

    thread.close().await;

    fixture.wait(|_| !worktree.exists()).await;

    checkout.write("bar", "");

    fixture
      .orchestrator
      .reopen_thread(CommandId::generate(), thread.id)
      .unwrap();

    thread.checkout().await;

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
    async fn woken<'a>(
      fixture: &'a Fixture,
      thread: ThreadHandle<'_>,
    ) -> RunHandle<'a> {
      let last =
        |state: &State| state.last_run(thread.id).map(|(id, _)| id).unwrap();

      let idle = fixture
        .wait(|state| state.running(thread.id).is_none())
        .await;

      fixture
        .orchestrator
        .configure(thread.id, "foo".into(), "baz".into())
        .await
        .unwrap();

      let before = last(&idle);

      let state = fixture.wait(|state| last(state) != before).await;

      fixture.run(last(&state))
    }

    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let first = thread.send("wake").await;

    fixture
      .wait(|state| {
        state.running(thread.id).is_none()
          && state
            .jobs(thread.id)
            .is_some_and(|(_, jobs)| jobs[0].title == "baz")
      })
      .await;

    let run = woken(&fixture, thread).await;

    let actual = run.completes().await;

    assert_eq!(fixture.state().jobs(thread.id), None);

    assert_eq!(
      actual,
      Run {
        changes: vec![FileChange {
          additions: 1,
          deletions: 0,
          path: "foo".into(),
        }],
        checkpoint: first.run().end,
        end: actual.end.clone(),
        ended: actual.ended,
        fresh: false,
        origin: Origin::Harness,
        session: first.run().session,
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
        ..Run::queued(thread.id, "baz".into())
      },
    );

    let hold = thread.send("wake hold").await;

    hold.completes().await;

    let cancelled = RunId::generate();

    let mut commit = Commit::new();

    for event in [
      Event::RunQueued {
        attachments: Vec::new(),
        fresh: false,
        id: cancelled,
        origin: Origin::User,
        prompt: "foo".into(),
        steer: false,
        thread: thread.id,
      },
      Event::RunCancelled { id: cancelled },
    ] {
      commit = commit.event(event);
    }

    orchestrator.log().commit(|_| Ok(commit)).unwrap();

    let run = woken(&fixture, thread).await;

    let next = thread.send("foo").await;

    run.cancel().await;

    next.completes().await;

    run.is(&CANCELLED);

    assert_eq!(run.run().checkpoint, hold.run().end);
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

    let kept = fixture.create(scratch, "baz").await;

    kept.checkout().await;

    let running = orchestrator
      .start_session(kept.id, &"foo".parse().unwrap())
      .await
      .unwrap();

    let project = fixture.project().await;

    let thread = fixture.create(project, "foo").await;

    let checkout = thread.checkout().await;

    let shared = ThreadId::generate();

    orchestrator
      .log()
      .append(Event::ThreadCreated {
        id: shared,
        parent: None,
        pending: false,
        project,
        title: "bar".into(),
        worktree: checkout.path().into(),
      })
      .unwrap();

    orchestrator
      .create_automation(CommandId::generate(), spec(project, every(60)), None)
      .unwrap();

    let session = orchestrator
      .start_session(thread.id, &"foo".parse().unwrap())
      .await
      .unwrap();

    orchestrator
      .start_session(shared, &"foo".parse().unwrap())
      .await
      .unwrap();

    let run = fixture.run(fixture.prompt(session, "wait"));

    run.starts().await;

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
      format!("thread `{}` has a running run", thread.id),
    );

    run.cancel().await;

    run.cancelled().await;

    orchestrator
      .log()
      .append(Event::QueuePaused { thread: thread.id })
      .unwrap();

    thread.send("foo").await;

    let command = CommandId::generate();

    let (removed, created) = tokio::join!(
      orchestrator.remove_project(command, project, true),
      orchestrator.create_thread(
        CommandId::generate(),
        project,
        "bar",
        Placement::Worktree { base: None }
      ),
    );

    removed.unwrap();

    created.unwrap();

    let state = fixture.state();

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
        vec![kept.id],
      ),
    );

    assert_eq!(
      orchestrator.log().store().attempts(command).unwrap().len(),
      3,
    );
  }

  #[tokio::test]
  async fn rename_and_pin() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.thread().await;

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

    assert!(state.threads()[&thread].pinned());

    orchestrator.pin_thread(thread, false).unwrap();

    assert!(!orchestrator.state().borrow().threads()[&thread].pinned());
  }

  #[tokio::test]
  async fn snooze() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.thread().await;

    let until = Timestamp::now() + Duration::from_hours(1);

    orchestrator.snooze_thread(thread, Some(until)).unwrap();

    orchestrator.tick(until - Duration::from_millis(1));

    assert_eq!(
      orchestrator.state().borrow().threads()[&thread].snoozed(),
      Some(until),
    );

    orchestrator.tick(until);

    assert_eq!(
      orchestrator.state().borrow().threads()[&thread].snoozed(),
      None
    );

    orchestrator
      .snooze_thread(thread, Some(Timestamp::from(1)))
      .unwrap();

    fixture
      .wait(|state| state.threads()[&thread].snoozed().is_none())
      .await;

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

    let project = fixture.project().await;

    let command = CommandId::generate();

    let configured = AutomationSpec {
      config: [("foo".into(), "baz".into())].into(),
      ..spec(project, every(1))
    };

    let home = fixture.create(project, "foo").await;

    let id = orchestrator
      .create_automation(command, configured.clone(), Some(home.id))
      .unwrap();

    assert_eq!(
      orchestrator
        .execute(
          Some(command),
          Command::CreateAutomation {
            spec: configured,
            thread: Some(home.id),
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

    assert_eq!(open(), home.id);

    home.close().await;

    let thread = open();

    assert_ne!(thread, home.id);

    assert_eq!(open(), thread);

    let due = orchestrator.state().borrow().automations()[&id]
      .next()
      .unwrap();

    orchestrator.tick(due);

    let state = fixture.state();

    let automation = &state.automations()[&id];

    assert_eq!(automation.next(), Some(due + Duration::from_mins(1)));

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

    fixture.run(run).completes().await;

    let completed = fixture.run(second).completes().await;

    let state = fixture.state();

    assert_eq!(state.automations()[&id].runs, [run, second]);

    assert_eq!(
      completed.transcript.items(),
      [Item::Message { text: "bar".into() }],
    );

    assert!(state.automations()[&id].next().is_some());

    orchestrator.pause_automation(id, true).unwrap();

    let (_, third) = orchestrator
      .run_automation(CommandId::generate(), id)
      .unwrap();

    fixture.run(third).completes().await;

    assert_eq!(fixture.state().automations()[&id].next(), None);
  }

  #[tokio::test]
  async fn automation_errors() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let project = fixture.project().await;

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

    let project = fixture.project().await;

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

    let due = automation().next().unwrap();

    let hour = Duration::from_hours(1);

    orchestrator.tick(due + Duration::from_mins(11));

    assert_eq!(
      automation(),
      Automation {
        runs: Vec::new(),
        skipped: Some(Orchestrator::MISSED.into()),
        spec: spec(project, hourly.clone()),
        state: AutomationState::Active {
          next: Some(due + hour)
        },
        thread: None,
      },
    );

    orchestrator.tick(due + hour + Duration::from_mins(5));

    let fired = automation();

    assert_eq!(fired.next(), Some(due + hour * 2));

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

    assert_eq!(automation().next(), fired.next());

    orchestrator
      .update_automation(id, spec(project, every(1)))
      .unwrap();

    assert_ne!(automation().next(), fired.next());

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

    assert_eq!(automation().next(), None);

    orchestrator.pause_automation(id, false).unwrap();

    assert!(automation().next().is_some());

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

    let project = fixture.project().await;

    let thread = fixture.create(project, "foo").await;

    let busy = thread.send("wait").await;

    busy.starts().await;

    assert_eq!(
      orchestrator
        .create_automation(
          CommandId::generate(),
          AutomationSpec {
            harness: "bar".parse().unwrap(),
            ..spec(project, every(1))
          },
          Some(thread.id),
        )
        .unwrap_err()
        .to_string(),
      format!("thread `{}` uses harness `foo`", thread.id),
    );

    let id = orchestrator
      .create_automation(
        CommandId::generate(),
        spec(project, every(1)),
        Some(thread.id),
      )
      .unwrap();

    let automation =
      || orchestrator.state().borrow().automations()[&id].clone();

    let due = automation().next().unwrap();

    orchestrator.tick(due);

    let [queued] = automation().runs[..] else {
      panic!("expected one run");
    };

    let later = automation().next().unwrap();

    orchestrator.tick(later);

    assert_eq!(
      automation(),
      Automation {
        runs: vec![queued],
        skipped: Some(Orchestrator::WAITING.into()),
        spec: spec(project, every(1)),
        state: AutomationState::Active {
          next: Some(later + Duration::from_mins(1))
        },
        thread: Some(thread.id),
      },
    );

    let queued = fixture.run(queued);

    assert_eq!(queued.run().thread, thread.id);

    queued.is(&RunState::Queued);

    queued.cancel().await;

    busy.cancel().await;

    busy.cancelled().await;

    orchestrator.tick(later + Duration::from_mins(1));

    let [_, fired] = automation().runs[..] else {
      panic!("expected two runs");
    };

    fixture.run(fired).completes().await;
  }

  async fn open<'a>(
    fixture: &'a Fixture,
    title: &str,
  ) -> (ThreadHandle<'a>, Checkout) {
    let thread = fixture.create(fixture.project().await, title).await;

    (thread, thread.checkout().await)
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
    thread: ThreadHandle<'_>,
    message: Option<&str>,
    publish: Publish,
  ) -> Thread {
    fixture
      .orchestrator
      .execute(
        None,
        Command::Commit {
          branch: None,
          files: None,
          message: message.map(str::to_owned),
          publish,
          thread: thread.id,
        },
      )
      .await
      .unwrap();

    fixture
      .wait(|state| {
        !matches!(
          state.threads()[&thread.id].commit,
          Some(CommitState::Committing { .. })
        )
      })
      .await;

    thread.thread()
  }

  #[tokio::test]
  async fn commit_message() {
    let fixture = Fixture::default();

    let (thread, checkout) = open(&fixture, "bar").await;

    for (path, content, expected) in [
      ("foo", "fail\n", "bar"),
      ("bar", "baz\n", "Foo bar\n\n- baz"),
    ] {
      checkout.write(path, content);

      settled(&fixture, thread, None, Publish::Commit).await;

      assert_eq!(checkout.git(&["log", "-1", "--format=%B"]), expected);
    }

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

    fixture
      .orchestrator
      .use_gh(Gh::new(|_, _| Box::pin(std::future::pending())));

    let repository = Checkout::new(&fixture.repository);

    repository.git(&["remote", "add", "origin", "https://github.com/foo/bar"]);

    for (key, value) in [
      ("protocol.https.allow", "never"),
      ("remote.origin.pushurl", "ssh://foo/bar"),
      ("ssh.variant", "simple"),
      (
        "core.sshCommand",
        "while kill -0 $PPID 2>/dev/null; do sleep 0.1; done; :",
      ),
    ] {
      repository.git(&["config", key, value]);
    }

    let (thread, checkout) = open(&fixture, "foo").await;

    checkout.write("foo", "bar\n");

    for (message, publish, expected) in [
      (
        None,
        Publish::PullRequest,
        "`gh auth status` did not finish within 100ms",
      ),
      (
        Some("foo"),
        Publish::Push,
        "`git push` did not finish within 100ms",
      ),
    ] {
      assert_eq!(
        settled(&fixture, thread, message, publish).await.commit,
        Some(CommitState::Failed {
          message: expected.into(),
        }),
      );
    }
  }

  #[tokio::test]
  async fn legacy_branch() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let gh = Arc::new(Mutex::new(FakeGh::default()));

    orchestrator.use_gh(FakeGh::gh(gh));

    let repository = Checkout::new(&fixture.repository);

    let remote = Checkout::new(&fixture.repository.with_file_name("remote"));

    repository.git(&["init", "-q", "--bare", remote.path().as_str()]);

    repository.git(&[
      "remote",
      "add",
      "origin",
      "https://github.com/foo/bar.git",
    ]);

    repository.git(&[
      "config",
      "remote.origin.pushurl",
      remote.path().as_str(),
    ]);

    let project = fixture.project().await;

    let id = ThreadId::generate();

    let branch = format!("mikage/{id}");

    let worktree = fixture.data.join("worktrees").join(id.to_string());

    repository.git(&[
      "worktree",
      "add",
      "--quiet",
      "-b",
      &branch,
      worktree.as_str(),
    ]);

    orchestrator
      .log()
      .commit(|_| {
        Ok(
          Commit::new()
            .event(Event::ThreadCreated {
              id,
              parent: None,
              pending: true,
              project,
              title: "foo".into(),
              worktree: worktree.clone(),
            })
            .event(Event::WorktreeAdded {
              base: Some(repository.git(&["rev-parse", "HEAD"])),
              branch: Some(branch.clone()),
              remote: Some("origin".into()),
              thread: id,
            }),
        )
      })
      .unwrap();

    let thread = fixture.handle(id);

    thread.close().await;

    fixture.wait(|_| !worktree.exists()).await;

    orchestrator
      .reopen_thread(CommandId::generate(), id)
      .unwrap();

    assert_eq!(
      thread.becomes(WorktreeState::Ready).await.branch,
      Some(branch.clone()),
    );

    let checkout = thread.checkout().await;

    assert_eq!(checkout.git(&["branch", "--show-current"]), branch);

    checkout.write("foo", "bar\n");

    assert_eq!(
      settled(&fixture, thread, None, Publish::PullRequest)
        .await
        .pull_request,
      Some(PullRequest {
        number: 1,
        status: Some(PullRequestStatus {
          checks: Checks::default(),
          review: None,
          state: PullRequestState::Open,
        }),
        title: "Foo bar".into(),
        url: "https://github.com/foo/bar/pull/1".into(),
      }),
    );

    assert_eq!(
      remote.git(&["rev-parse", &branch]),
      checkout.git(&["rev-parse", "HEAD"]),
    );

    repository.git(&["merge", "--quiet", "--ff-only", &branch]);

    cleaned(&fixture, &[(SettingKey::DeleteMerged, "true")]).await;

    assert!(!worktree.exists());

    assert_eq!(repository.git(&["branch", "--list", &branch]), "");
  }

  #[tokio::test]
  async fn pull_request_status() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let gh = Arc::new(Mutex::new(FakeGh::default()));

    orchestrator.use_gh(FakeGh::gh(gh.clone()));

    gh.lock()
      .unwrap()
      .run(&["pr", "create", "--title", "foo", "--body", "bar"])
      .unwrap();

    let opened = |thread| Event::PullRequestOpened {
      pull_request: PullRequest {
        number: 1,
        status: None,
        title: "foo".into(),
        url: "https://github.com/foo/bar/pull/1".into(),
      },
      thread,
    };

    let status = |thread: ThreadId| {
      fixture.state().threads()[&thread]
        .pull_request
        .as_ref()
        .unwrap()
        .status
    };

    let refresh = |thread| async move {
      assert_eq!(
        orchestrator
          .execute(None, Command::Refresh { thread })
          .await
          .unwrap(),
        Response::Done,
      );
    };

    let changes = || {
      orchestrator
        .subscribe(0)
        .unwrap()
        .records
        .into_iter()
        .filter(|record| {
          matches!(record.event, Event::PullRequestChanged { .. })
        })
        .count()
    };

    let open = PullRequestStatus {
      checks: Checks::default(),
      review: None,
      state: PullRequestState::Open,
    };

    let [first, second] = [fixture.thread().await, fixture.thread().await];

    for thread in [first, second] {
      fixture.handle(thread).becomes(WorktreeState::Ready).await;
    }

    orchestrator.log().append(opened(first)).unwrap();

    orchestrator.use_gh(Gh::program("/foo"));

    refresh(first).await;

    gh.lock().unwrap().offline = true;

    orchestrator.use_gh(FakeGh::gh(gh.clone()));

    refresh(first).await;

    assert_eq!(status(first), None);

    gh.lock().unwrap().offline = false;

    for _ in 0..2 {
      refresh(first).await;

      assert_eq!(status(first), Some(open));
    }

    assert_eq!(changes(), 1);

    tokio::time::pause();

    let interval = Timing::default().pull_requests;

    let draft = PullRequestStatus {
      checks: Checks {
        failing: 0,
        passing: 1,
        pending: 0,
      },
      review: Some(ReviewDecision::Approved),
      state: PullRequestState::Draft,
    };

    {
      let mut gh = gh.lock().unwrap();

      let view = gh.view.as_mut().unwrap();

      view.is_draft = true;
      view.review_decision = "APPROVED".into();
      view.status_check_rollup = vec![serde_json::json!({"state": "SUCCESS"})];
    }

    tokio::time::advance(interval).await;

    fixture.wait(|_| status(first) == Some(draft)).await;

    gh.lock().unwrap().view.as_mut().unwrap().state = "MERGED".into();

    tokio::time::advance(interval).await;

    let merged = PullRequestStatus {
      state: PullRequestState::Merged,
      ..draft
    };

    fixture.wait(|_| status(first) == Some(merged)).await;

    orchestrator.log().append(opened(second)).unwrap();

    gh.lock().unwrap().view.as_mut().unwrap().state = "CLOSED".into();

    tokio::time::advance(interval).await;

    fixture
      .wait(|_| {
        status(second)
          == Some(PullRequestStatus {
            state: PullRequestState::Closed,
            ..draft
          })
      })
      .await;

    assert_eq!(status(first), Some(merged));
  }

  #[tokio::test]
  async fn sync() {
    let fixture = Fixture::default();

    let repository = Checkout::new(&fixture.repository);

    let remote = fixture.repository.with_file_name("remote");

    repository.git(&["init", "-q", "--bare", remote.as_str()]);

    repository.git(&["remote", "add", "origin", remote.as_str()]);

    let (thread, checkout) = open(&fixture, "foo").await;

    let sync = async |command: Command| {
      fixture.orchestrator.execute(None, command).await.unwrap();

      fixture
        .wait(|state| {
          !matches!(
            state.threads()[&thread.id].commit,
            Some(CommitState::Committing { .. })
          )
        })
        .await;

      thread.thread()
    };

    let pull = || sync(Command::Pull { thread: thread.id });

    let push = || {
      sync(Command::Push {
        branch: None,
        thread: thread.id,
      })
    };

    let failed = |message: &str| {
      Some(CommitState::Failed {
        message: message.into(),
      })
    };

    let synced = || {
      Some(CommitState::Committed {
        commit: checkout.git(&["rev-parse", "HEAD"]),
        pushed: true,
      })
    };

    checkout.write("foo", "bar\n").commit("foo");

    let pulled = pull().await;

    assert_eq!(
      pulled.commit,
      failed(
        "Current branch has no upstream configured. Push with upstream first.",
      ),
    );

    assert_eq!(pulled.upstream, None);

    checkout.write("bar", "baz\n");

    let pushed = push().await;

    assert_eq!(pushed.commit, synced());

    assert!(pushed.uncommitted);

    assert_eq!(
      pushed.upstream,
      Some(Upstream {
        ahead: 0,
        behind: 0,
      }),
    );

    assert_eq!(checkout.git(&["status", "--porcelain"]), "?? bar");

    assert_eq!(
      pull().await.commit,
      failed("Commit or discard your changes before pulling."),
    );

    let branch = checkout.git(&["branch", "--show-current"]);

    let other = Checkout::new(&fixture.repository.with_file_name("other"));

    repository.git(&[
      "clone",
      "-q",
      "--branch",
      &branch,
      remote.as_str(),
      other.path().as_str(),
    ]);

    other.write("baz", "qux\n").commit("baz");

    other.git(&["push", "-q"]);

    checkout.commit("bar");

    let pulled = pull().await;

    assert_eq!(
      pulled.commit,
      failed("Branch has diverged from upstream. Rebase or merge first."),
    );

    assert_eq!(
      pulled.upstream,
      Some(Upstream {
        ahead: 1,
        behind: 1,
      }),
    );

    checkout.git(&["reset", "-q", "--hard", "HEAD~1"]);

    let pulled = pull().await;

    assert_eq!(pulled.commit, synced());

    assert_eq!(
      pulled.upstream,
      Some(Upstream {
        ahead: 0,
        behind: 0,
      }),
    );

    assert_eq!(
      checkout.git(&["rev-parse", "HEAD"]),
      other.git(&["rev-parse", "HEAD"]),
    );

    thread.send("wait").await.starts().await;

    assert_eq!(
      fixture
        .orchestrator
        .execute(None, Command::Pull { thread: thread.id })
        .await
        .unwrap_err()
        .to_string(),
      "A run is queued or running in this worktree. Pull when it finishes.",
    );
  }

  #[tokio::test]
  async fn switch_branch() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let repository = Checkout::new(&fixture.repository);

    repository.git(&["branch", "old"]);

    repository.write("new", "foo\n").commit("new");

    let (thread, checkout) = open(&fixture, "foo").await;

    let trunk = repository.git(&["branch", "--show-current"]);

    let execute = async |command: Command| {
      orchestrator
        .execute(None, command)
        .await
        .map_err(|error| error.to_string())
    };

    let switch = async |branch: &str| {
      execute(Command::SwitchBranch {
        branch: branch.into(),
        thread: thread.id,
      })
      .await
      .map(|_| thread.thread().branch)
    };

    let create = async |branch: &str| {
      execute(Command::CreateBranch {
        branch: branch.into(),
        thread: thread.id,
      })
      .await
      .unwrap();
    };

    let added = |path: &str| FileChange {
      additions: 1,
      deletions: 0,
      path: path.into(),
    };

    create("bar").await;

    assert_eq!(thread.thread().branch.as_deref(), Some("bar"));

    assert_eq!(checkout.git(&["branch", "--show-current"]), "bar");

    assert_eq!(
      execute(Command::Branches {
        project: fixture.project().await,
        thread: Some(thread.id),
      })
      .await,
      Ok(Response::Branches {
        branches: vec![
          "bar".into(),
          trunk.clone(),
          "mikage/foo".into(),
          "old".into(),
        ],
        current: Some("bar".into()),
        default: Some(trunk.clone()),
        occupied: vec![trunk.clone()],
      }),
    );

    checkout.write("foo", "bar\n").commit("foo");

    checkout.write("foo", "baz\n").write("qux", "foo\n");

    assert_eq!(
      switch("mikage/foo").await,
      Err(
        "Your local changes would be overwritten by switching branches. \
         Commit, stash, or discard them, then switch again."
          .into(),
      ),
    );

    assert_eq!(thread.thread().branch.as_deref(), Some("bar"));

    checkout.git(&["checkout", "--quiet", "--", "foo"]);

    assert_eq!(switch("mikage/foo").await, Ok(Some("mikage/foo".into())));

    assert_eq!(checkout.git(&["status", "--porcelain"]), "?? qux");

    assert_eq!(switch("bar").await, Ok(Some("bar".into())));

    create("baz").await;

    assert_eq!(thread.thread().changes, [added("foo"), added("qux")]);

    assert_eq!(switch("old").await, Ok(Some("old".into())));

    assert_eq!(
      thread.thread().base,
      Some(repository.git(&["rev-parse", "old"])),
    );

    assert_eq!(thread.thread().changes, [added("qux")]);

    assert_eq!(switch("bar").await, Ok(Some("bar".into())));

    assert_eq!(thread.thread().changes, [added("foo"), added("qux")]);

    let run = thread.send("wait").await;

    run.starts().await;

    assert_eq!(
      switch("mikage/foo").await,
      Err(
        "A run is queued or running in this worktree. Switch branches when \
         it finishes."
          .into(),
      ),
    );

    orchestrator.end_session(run.session()).await.unwrap();

    run.fails("session ended").await;

    std::fs::remove_file(checkout.path().join("qux")).unwrap();

    closed(orchestrator, thread.id);

    repository.git(&["merge", "--quiet", "--ff-only", "bar"]);

    assert_eq!(
      cleaned(&fixture, &[(SettingKey::DeleteMerged, "true")])
        .await
        .summary(),
      "1 removed, 0 kept",
    );

    assert!(!checkout.path().exists());

    assert_eq!(
      repository.git(&["branch", "--list", "--format=%(refname:short)"]),
      format!("bar\nbaz\n{trunk}\nmikage/foo\nold"),
    );
  }

  #[tokio::test]
  async fn pull_request() {
    let fixture = Fixture::default();

    let gh = Arc::new(Mutex::new(FakeGh::default()));

    fixture.orchestrator.use_gh(FakeGh::gh(gh.clone()));

    let (local, _) = open(&fixture, "foo").await;

    assert_eq!(
      fixture
        .orchestrator
        .execute(
          None,
          Command::Commit {
            branch: None,
            files: None,
            message: None,
            publish: Publish::PullRequest,
            thread: local.id,
          },
        )
        .await
        .unwrap_err()
        .to_string(),
      r#"Add an "origin" remote before creating a pull request."#,
    );

    let repository = Checkout::new(&fixture.repository);

    let remote = Checkout::new(&fixture.repository.with_file_name("remote"));

    repository.git(&["init", "-q", "--bare", remote.path().as_str()]);

    repository.git(&[
      "remote",
      "add",
      "origin",
      "https://github.com/foo/bar.git",
    ]);

    repository.git(&[
      "config",
      "remote.origin.pushurl",
      remote.path().as_str(),
    ]);

    repository.git(&["config", "protocol.https.allow", "never"]);

    let (thread, checkout) = open(&fixture, "bar").await;

    let publish = || settled(&fixture, thread, None, Publish::PullRequest);

    checkout.write("foo", "bar\n");

    thread.send("baz").await;

    let pull_request = PullRequest {
      number: 1,
      status: Some(PullRequestStatus {
        checks: Checks::default(),
        review: None,
        state: PullRequestState::Open,
      }),
      title: "Foo bar".into(),
      url: "https://github.com/foo/bar/pull/1".into(),
    };

    for _ in 0..2 {
      let published = publish().await;

      assert_eq!(published.pull_request, Some(pull_request.clone()));

      assert_eq!(
        published.commit,
        Some(CommitState::Committed {
          commit: checkout.git(&["rev-parse", "HEAD"]),
          pushed: true,
        }),
      );
    }

    assert_eq!(
      remote.git(&[
        "log",
        "-1",
        "--format=%s",
        &thread.thread().branch.unwrap(),
      ]),
      "Foo bar",
    );

    assert_eq!(
      gh.lock().unwrap().log.join("\n"),
      indoc::indoc! {"
        auth status --hostname github.com
        pr view --json number,state,title,url
        repo view --json defaultBranchRef --jq .defaultBranchRef.name
        pr create --title Foo bar --body ## Summary
        - USER: baz
        -  1 file changed, 1 insertion(+)
        - +bar
        pr view --json number,state,title,url
        pr view https://github.com/foo/bar/pull/1 --json isDraft,reviewDecision,state,statusCheckRollup
        auth status --hostname github.com
        pr view --json number,state,title,url
        pr view https://github.com/foo/bar/pull/1 --json isDraft,reviewDecision,state,statusCheckRollup"},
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

    gh.lock().unwrap().view.as_mut().unwrap().review_decision =
      "APPROVED".into();

    assert_eq!(
      settled(&fixture, thread, None, Publish::Push)
        .await
        .pull_request,
      Some(PullRequest {
        status: Some(PullRequestStatus {
          checks: Checks::default(),
          review: Some(ReviewDecision::Approved),
          state: PullRequestState::Open,
        }),
        ..pull_request.clone()
      }),
    );

    gh.lock().unwrap().restricted = true;

    assert_eq!(
      publish().await.pull_request,
      Some(PullRequest {
        status: None,
        ..pull_request
      }),
    );

    gh.lock().unwrap().offline = true;

    assert_eq!(
      publish().await.commit,
      Some(CommitState::Failed {
        message: "`gh pr view --json number,state,title,url` failed: error \
                  connecting to api.github.com"
          .into(),
      }),
    );

    for (url, gh, expected) in [
      (
        "https://github.example.com/foo/bar",
        FakeGh::gh(gh.clone()),
        "GitHub is not authenticated on this server. Sign in or configure \
         credentials using the `gh` tool on the server host to enable \
         change request features.",
      ),
      (
        "https://gitlab.com/foo/bar",
        FakeGh::gh(gh.clone()),
        "Remote `origin` (`https://gitlab.com/foo/bar`) is not on GitHub. \
         No pull request was opened.",
      ),
      (
        "https://github.com/foo/bar",
        Gh::program("/foo"),
        "GitHub is not available on this server: Install the GitHub \
         command-line tool (`gh`) via https://cli.github.com/ or your \
         package manager (for example `brew install gh`).",
      ),
    ] {
      repository.git(&["remote", "set-url", "origin", url]);

      fixture.orchestrator.use_gh(gh);

      assert_eq!(
        publish().await.commit,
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
        since: None,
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
      orchestrator.log().append(event).unwrap();
    }

    let transcript =
      Transcript::from(vec![Item::Message { text: "foo".into() }]);

    orchestrator.0.streams.push(
      run,
      session,
      AgentEvent::MessageChunk { text: "foo".into() },
    );

    orchestrator.flush(run);

    orchestrator.log().append(started).unwrap();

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
      Fake::acp(),
      vec![Fixture::harness("foo", &[])],
      Timing::default(),
    )
    .unwrap();

    orchestrator.serve(None);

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
  async fn suggest() {
    let fixture = Fixture::default();

    let orchestrator = &fixture.orchestrator;

    let thread = fixture.start().await;

    let run = thread.send("foo").await;

    fixture
      .wait(|state| state.suggestion(thread.id) == Some((run.id, "baz")))
      .await;

    let cancelled = thread.send("wait").await;

    cancelled.says("wait").await;

    assert_eq!(fixture.state().suggestion(thread.id), None);

    cancelled.cancel().await;

    cancelled.cancelled().await;

    orchestrator
      .0
      .harnesses
      .configure(vec![Change {
        key: SettingKey::Suggestions,
        scope: Scope::Global,
        value: Some(SettingValue::Bool(false)),
      }])
      .unwrap();

    let off = thread.send("foo").await;

    off.completes().await;

    for ended in [cancelled, off] {
      orchestrator.suggest(ended.id).await.unwrap();

      assert_eq!(ended.run().suggestion, None);
    }
  }

  #[tokio::test]
  async fn summarize() {
    let fixture = Fixture::default();

    let thread = fixture.start().await;

    let run = thread.send("steps").await;

    thread.send("wait").await;

    fixture
      .wait(|state| !state.runs()[&run.id].summaries.is_empty())
      .await;

    assert_eq!(
      run.completes().await.summaries,
      [(0, "Foo 1".into())].into(),
    );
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
