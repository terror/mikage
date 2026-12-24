use super::*;

#[cfg(test)]
mod tests;

#[derive(Clone)]
pub struct Orchestrator(Arc<Inner>);

struct Inner {
  data: Utf8PathBuf,
  failed: watch::Sender<Option<Failure>>,
  gh: Mutex<Gh>,
  harnesses: Arc<Harnesses>,
  lanes: Lanes,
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

    let dirty = Repository::dirty(worktree, files.filter(|_| made)).await?;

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

        let settle = {
          let state = self.log().read();

          state.thread(id).is_ok_and(Thread::is_open)
            && state.queue(id).is_empty()
        };

        if settle {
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
      lanes: Lanes::default(),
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

    let _lane = match &effect {
      Ok(effect) => self.0.lanes.enter(effect.lane()).await,
      Err(_) => None,
    };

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

    ensure! {
      !Repository::dirty(worktree, None).await?,
      error::PullUncommitted,
    }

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
          Ok(Commit::new().event(Self::unscheduled(state, thread)))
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

    tokio::pin!(abandon);

    let opened = tokio::select! {
      opened = open => opened,
      () = &mut abandon => return error::SessionAbandoned { thread }.fail(),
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

    let restored = tokio::select! {
      restored = self.restore_choices(id, thread, &options) => restored,
      () = abandon => error::SessionAbandoned { thread }.fail(),
    };

    if let Err(error) = restored {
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

  fn unscheduled(state: &State, thread: ThreadId) -> Event {
    if state.queue(thread).is_empty() {
      Event::QueueResumed { thread }
    } else {
      Event::QueuePaused { thread }
    }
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

      let unscheduled = state
        .threads()
        .get(&thread)
        .and_then(Thread::resuming)
        .map(|_| Self::unscheduled(state, thread));

      Ok(
        Commit::new()
          .events(unscheduled)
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
