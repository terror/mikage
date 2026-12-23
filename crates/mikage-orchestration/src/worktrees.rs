use super::*;

pub(crate) struct Worktrees {
  changing: tokio::sync::Mutex<()>,
  cleaning: tokio::sync::Mutex<()>,
  diffing: tokio::sync::Mutex<()>,
  fetching: tokio::sync::Mutex<()>,
  leases: Arc<watch::Sender<BTreeSet<Utf8PathBuf>>>,
  log: Arc<Log>,
  reserved: Arc<watch::Sender<BTreeSet<Utf8PathBuf>>>,
  root: Utf8PathBuf,
  tails: Mutex<BTreeMap<ThreadId, Vec<String>>>,
  timing: Timing,
}

impl Worktrees {
  const CHECKPOINTS: &str = "refs/mikage/checkpoints";

  const DIRECTORY: &str = "worktrees";

  const LINE: usize = 400;

  const TAIL: usize = 4;

  async fn add(
    &self,
    repository: &Repository,
    id: ThreadId,
    thread: &Thread,
    base: Option<&str>,
    parent: Option<&Utf8Path>,
    fetch: Option<&str>,
  ) -> Result<Option<(Owned, bool)>> {
    let worktree = &thread.worktree;

    let owned = {
      let _changing = self.changing.lock().await;

      let Some(owned) =
        self.own(&self.log.read(), Some(repository.root()), worktree)
      else {
        return Ok(None);
      };

      Self::vacate(&owned)?;

      repository.clear_worktree(&owned).await?;

      owned
    };

    if worktree.exists() {
      return Ok(Some((owned, false)));
    }

    let fetched = match fetch {
      Some(name) => {
        if matches!(repository.upstream(name).await, Ok(Some(_))) {
          self.log.append(Event::WorktreeProgressed {
            stage: WorktreeStage::Fetching,
            thread: id,
          })?;
        }

        self.fetch(repository, name).await.unwrap_or_else(|error| {
          eprintln!(
            "starting from the local `{name}` of `{}`: {}",
            repository.root(),
            ErrorChain(&error),
          );

          None
        })
      }
      None => None,
    };

    let base = match (fetched, base, parent) {
      (Some(fetched), _, _) => Some(fetched),
      (None, Some(base), _) => Some(base.to_owned()),
      (None, None, Some(parent)) => Some(Repository::head(parent).await?),
      (None, None, None) => None,
    };

    let recorded = thread
      .branch
      .clone()
      .or_else(|| {
        self
          .log
          .read()
          .threads()
          .values()
          .filter(|other| other.worktree == thread.worktree)
          .find_map(|other| other.branch.clone())
      })
      .or_else(|| thread.named.clone());

    let branch = match recorded {
      Some(branch) => branch,
      None => self.name(id, repository).await?,
    };

    self.log.append(Event::WorktreeProgressed {
      stage: WorktreeStage::CheckingOut,
      thread: id,
    })?;

    let _changing = self.changing.lock().await;

    let Some(owned) =
      self.own(&self.log.read(), Some(repository.root()), worktree)
    else {
      return Ok(None);
    };

    repository
      .add_worktree(&owned, &branch, base.as_deref())
      .await?;

    Ok(Some((owned, true)))
  }

  async fn cancelled(&self, id: ThreadId) {
    self.log.until(|state| Self::stopped(state, id)).await;
  }

  pub(crate) async fn checkpoint(
    &self,
    thread: ThreadId,
    run: RunId,
  ) -> Result {
    let checkpoint =
      Self::save(&self.log.thread(thread)?.worktree, thread, &run.to_string())
        .await?;

    self.log.append(Event::RunCheckpointed {
      checkpoint,
      id: run,
    })
  }

  pub(crate) async fn checkpoint_end(&self, run: RunId) -> Result {
    let Some((thread, start)) = self
      .log
      .read()
      .runs()
      .get(&run)
      .and_then(|run| Some((run.thread, run.checkpoint.clone()?)))
    else {
      return Ok(());
    };

    let worktree = self.log.thread(thread)?.worktree;

    let end = Self::save(&worktree, thread, &format!("{run}-end")).await?;

    let files = Repository::changes(&worktree, &start, &end).await?;

    self.log.append(Event::RunDiffed {
      checkpoint: end,
      files,
      id: run,
    })
  }

  pub(crate) async fn clean(&self, command: CommandId) -> Result<CleanupId> {
    self
      .cleanup(command, true)
      .await?
      .context(error::CleanupOff)
  }

  pub(crate) async fn clean_one(
    &self,
    cleanup: CleanupId,
    thread: ThreadId,
    path: &Utf8Path,
  ) -> Result<Vec<Event>> {
    let found = self.log.thread(thread).ok();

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
            Repository::open(&self.log.project(found.project)?.root).await?
          }
          None => Repository::linked(path).await?,
        };

        let size = path.as_std_path().to_owned();

        let bytes = tokio::task::spawn_blocking(move || Self::size(&size))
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
            Self::forget(&repository, thread).await?;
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

  pub(crate) async fn cleanup(
    &self,
    command: CommandId,
    manual: bool,
  ) -> Result<Option<CleanupId>> {
    let _cleaning = self.cleaning.lock().await;

    let (running, global, any, mut candidates) = {
      let state = self.log.read();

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
      candidates.extend(self.orphans(self.log.read().threads()));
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

    let commit = Commit::new()
      .effects(threads.iter().map(|(thread, path)| {
        Effect::CleanWorktree {
          cleanup: id,
          path: path.clone(),
          thread: *thread,
        }
        .enqueue(command)
      }))
      .event(Event::CleanupStarted {
        entries,
        id,
        threads: threads.iter().map(|(thread, _)| *thread).collect(),
      });

    self.log.decide(|_| Ok((Some(id), commit)))
  }

  async fn delete(
    &self,
    repository: &Repository,
    lease: &Lease,
    keep: Keep,
  ) -> Result<Option<&'static str>> {
    let _changing = self.changing.lock().await;

    let worktree = lease.path();

    let Some(owned) =
      self.own(&self.log.read(), Some(repository.root()), worktree)
    else {
      return Ok(Some("files mikage does not own"));
    };

    Self::vacate(&owned)?;

    if !worktree.exists() {
      repository.clear_worktree(&owned).await?;

      return Ok(None);
    }

    let unsaved = Self::unsaved(worktree, keep).await?;

    if unsaved.is_none() {
      let removed = repository.remove_worktree(&owned).await;

      Self::vacate(&owned)?;

      if worktree.exists() {
        removed?;
      }
    }

    Ok(unsaved)
  }

  pub(crate) async fn diff(
    &self,
    thread: ThreadId,
    options: &DiffOptions,
  ) -> Result<Vec<FileDiff>> {
    let Some((worktree, base, snapshot)) = self.refresh(thread).await? else {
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

  pub(crate) async fn discard(
    &self,
    repository: &Repository,
    thread: ThreadId,
    worktree: &Utf8Path,
    keep: Keep,
  ) -> Result<Option<&'static str>> {
    let _reserved = self.reserve(worktree).await;

    let lease = self.log.decide(|state| {
      let lease = if Self::shared(state, thread, worktree) {
        None
      } else {
        self.take(worktree)
      };

      Ok((lease, Commit::new()))
    })?;

    match lease {
      Some(lease) => self.delete(repository, &lease, keep).await,
      None => Ok(Some("another open thread")),
    }
  }

  pub(crate) async fn ensure(&self, id: ThreadId) -> Result<Thread> {
    let thread = self.log.thread(id)?;

    match thread.worktree_state {
      WorktreeState::Cancelled
      | WorktreeState::Failed { .. }
      | WorktreeState::Ready => {}
      WorktreeState::Adding
      | WorktreeState::Removed
      | WorktreeState::Setup { .. } => {
        let prepared = self.prepare(id, &thread, &thread.request).await;

        let events = match prepared {
          Err(error)
            if matches!(
              self.log.thread(id)?.worktree_state,
              WorktreeState::Setup { .. }
            ) =>
          {
            vec![Self::failed(id, &error)]
          }
          prepared => prepared?,
        };

        self.log.commit(|_| Ok(Commit::new().events(events)))?;
      }
    }

    let thread = self.log.thread(id)?;

    match thread.worktree_state {
      WorktreeState::Cancelled => error::WorktreeCancelled { id }.fail(),
      WorktreeState::Failed { message } => {
        error::WorktreeFailed { id, message }.fail()
      }
      WorktreeState::Adding
      | WorktreeState::Ready
      | WorktreeState::Removed
      | WorktreeState::Setup { .. } => Ok(thread),
    }
  }

  async fn evaluate(&self, id: ThreadId, path: &Utf8Path) -> Result<Verdict> {
    let (rules, thread, busy, shared, owned, activity) = {
      let state = self.log.read();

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
        self.own(&state, None, path).is_some(),
        state.active_at(id).map(Timestamp::from),
      )
    };

    let Some(rules) = rules else {
      return Ok(Verdict::Skip);
    };

    if !owned {
      return Ok(Verdict::Skip);
    }

    let Some(thread) = thread else {
      if !path.join(".git").is_file() {
        return Ok(Verdict::Skip);
      }

      return Ok(match Self::unsaved(path, rules.keep).await? {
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
      Repository::open(&self.log.project(thread.project)?.root).await?;

    let default = repository.default_branch().await?;

    let closed = !thread.is_open();

    let (branch, named) = (thread.branch, thread.named);

    let merged = match &branch {
      Some(branch) if rules.merged => {
        repository.merged(&default, branch).await?
          && (closed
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
      && (closed || thread.archived)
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

    if let Some(local) = Self::unsaved(path, rules.keep).await? {
      return Ok(Verdict::Keep {
        reason: format!("has {local}"),
      });
    }

    Ok(Verdict::Remove {
      branch: branch.filter(|branch| merged && named.as_ref() == Some(branch)),
      keep: rules.keep,
    })
  }

  fn failed(thread: ThreadId, error: &Error) -> Event {
    Event::WorktreeFailed {
      message: ErrorChain(error).to_string(),
      thread,
    }
  }

  pub(crate) async fn fetch(
    &self,
    repository: &Repository,
    name: &str,
  ) -> Result<Option<String>> {
    let timeout = self.timing.fetch;

    tokio::time::timeout(timeout, async {
      let _fetching = self.fetching.lock().await;

      repository.fetch(name).await
    })
    .await
    .ok()
    .context(error::Timeout {
      command: "git fetch",
      timeout,
    })?
  }

  pub(crate) async fn follow(
    &self,
    seen: &mut BTreeMap<Utf8PathBuf, Position>,
  ) {
    let checkouts = {
      let state = self.log.read();

      state
        .threads()
        .iter()
        .filter(|(id, thread)| {
          thread.is_open()
            && thread.worktree_state == WorktreeState::Ready
            && state.in_checkout(**id)
        })
        .map(|(id, thread)| (thread.worktree.clone(), *id))
        .collect::<BTreeMap<Utf8PathBuf, ThreadId>>()
    };

    seen.retain(|worktree, _| checkouts.contains_key(worktree));

    for (worktree, thread) in checkouts {
      let Ok(position) = Repository::position(&worktree).await else {
        continue;
      };

      if seen.get(&worktree) == Some(&position) {
        continue;
      }

      seen.insert(worktree, position);

      if let Err(error) = self.refresh(thread).await {
        eprintln!(
          "error: failed to follow the checkout of thread `{thread}`: {}",
          ErrorChain(&error)
        );
      }
    }
  }

  pub(crate) async fn forget(
    repository: &Repository,
    thread: ThreadId,
  ) -> Result {
    repository
      .delete_refs(&format!("{}/{thread}", Self::CHECKPOINTS))
      .await
  }

  pub(crate) async fn lease(&self, id: ThreadId) -> Result<Lease> {
    loop {
      self.log.until(|state| state.running(id).is_none()).await;

      let (worktree, lease) = self.log.decide(|state| {
        let worktree = &state.thread(id)?.worktree;

        ensure! {
          !state.worktree_busy(id),
          error::WorktreeShared { id },
        }

        let lease = if state.running(id).is_some() {
          None
        } else {
          self.take(worktree)
        };

        Ok(((worktree.clone(), lease), Commit::new()))
      })?;

      if let Some(lease) = lease {
        return Ok(lease);
      }

      self.released(&worktree).await;
    }
  }

  pub(crate) fn leased(&self, worktree: &Utf8Path) -> bool {
    self.leases.borrow().contains(worktree)
  }

  async fn name(
    &self,
    id: ThreadId,
    repository: &Repository,
  ) -> Result<String> {
    let taken = repository
      .taken()
      .await?
      .into_iter()
      .map(|branch| branch.to_ascii_lowercase())
      .collect::<Vec<String>>();

    self.log.decide(|state| {
      let thread = state.thread(id)?;

      let name = state.settings().branch_prefix(Some(thread.project)).name(
        &thread.title,
        id,
        |name| {
          let name = name.to_ascii_lowercase();

          state.branch_taken(&name)
            || taken.iter().any(|branch| {
              branch
                .strip_prefix(&name)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
            })
        },
      );

      let commit = if thread.is_open() {
        Commit::new().event(Event::WorktreeBranched {
          branch: Some(name.clone()),
          remote: thread.remote.clone(),
          thread: id,
        })
      } else {
        Commit::new()
      };

      Ok((name, commit))
    })
  }

  pub(crate) fn new(data: &Utf8Path, log: Arc<Log>, timing: Timing) -> Self {
    Self {
      changing: tokio::sync::Mutex::default(),
      cleaning: tokio::sync::Mutex::default(),
      diffing: tokio::sync::Mutex::default(),
      fetching: tokio::sync::Mutex::default(),
      leases: Arc::default(),
      log,
      reserved: Arc::default(),
      root: data.join(Self::DIRECTORY),
      tails: Mutex::default(),
      timing,
    }
  }

  fn orphans(
    &self,
    threads: &BTreeMap<ThreadId, Thread>,
  ) -> Vec<(ThreadId, Utf8PathBuf)> {
    std::fs::read_dir(&self.root)
      .into_iter()
      .flatten()
      .flatten()
      .filter_map(|entry| {
        let path = Utf8PathBuf::try_from(entry.path()).ok()?;

        let thread = path.file_name()?.parse::<ThreadId>().ok()?;

        (!threads.contains_key(&thread)).then_some((thread, path))
      })
      .collect()
  }

  pub(crate) fn own(
    &self,
    state: &State,
    repository: Option<&Utf8Path>,
    path: &Utf8Path,
  ) -> Option<Owned> {
    let roots = state
      .projects()
      .values()
      .map(|project| project.root.as_path())
      .chain(repository);

    Owned::new(&self.root, path, roots)
  }

  pub(crate) fn path(&self, thread: ThreadId) -> Utf8PathBuf {
    self.root.join(thread.to_string())
  }

  pub(crate) async fn pause_changes(
    &self,
    root: &Utf8Path,
  ) -> Option<tokio::sync::MutexGuard<'_, ()>> {
    let inside = Owned::resolve(self.root.as_std_path())
      .is_ok_and(|worktrees| root.as_std_path().starts_with(worktrees));

    if inside {
      Some(self.changing.lock().await)
    } else {
      None
    }
  }

  pub(crate) async fn prepare(
    &self,
    id: ThreadId,
    thread: &Thread,
    request: &WorktreeRequest,
  ) -> Result<Vec<Event>> {
    let WorktreeRequest {
      base,
      checkpoint,
      fetch,
    } = request;

    let (base, fetch) = (base.as_deref(), fetch.as_deref());

    let _reserved = self.reserve(&thread.worktree).await;

    let root = self.log.project(thread.project)?.root;

    let repository = Repository::open(&root).await?;

    let parent = match thread.parent {
      Some(parent) => Some(self.log.thread(parent)?.worktree)
        .filter(|parent| *parent != thread.worktree),
      None => None,
    };

    let added = tokio::select! {
      biased;
      () = self.cancelled(id) => return Ok(Vec::new()),
      added = self.add(
        &repository,
        id,
        thread,
        base,
        parent.as_deref(),
        fetch,
      ) => added?,
    };

    if let Some(checkpoint) = checkpoint
      && matches!(added, Some((_, true)))
    {
      self.restore(id, checkpoint).await?;
    }

    if let Some((owned, fresh)) = added {
      let unprepared =
        fresh || matches!(thread.worktree_state, WorktreeState::Setup { .. });

      let prepared = if unprepared {
        self.setup(id, &owned, &root).await
      } else {
        Ok(SetupOutcome::Finished)
      };

      if fresh {
        repository.unlock_worktree(&owned).await?;
      }

      match prepared {
        Ok(SetupOutcome::Finished) => {}
        Ok(SetupOutcome::Cancelled) => return Ok(Vec::new()),
        Err(_) if Self::stopped(&self.log.read(), id) => {
          return Ok(Vec::new());
        }
        Err(error) => return Ok(vec![Self::failed(id, &error)]),
      }
    }

    let head = Repository::head(&thread.worktree).await?;

    let base = base.filter(|_| fetch.is_none());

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

  async fn read(
    &self,
    thread: ThreadId,
    switched: bool,
  ) -> Result<Option<(Utf8PathBuf, String, Snapshot)>> {
    let _diffing = self.diffing.lock().await;

    let Thread { base, worktree, .. } = self.log.thread(thread)?;

    if !worktree.exists() {
      return Ok(None);
    }

    let repository = Repository::open(&worktree).await?;

    let fork = if switched {
      Some(repository.fork().await?)
    } else {
      None
    };

    let base = fork.clone().or(base).or_else(|| {
      self
        .log
        .read()
        .threads()
        .values()
        .filter(|thread| thread.worktree == worktree)
        .find_map(|thread| thread.base.clone())
    });

    let branch = if base.is_some() {
      Repository::branch(&worktree).await?
    } else {
      None
    };

    let remote = repository.remote().await?;

    let base = base.unwrap_or_else(|| "HEAD".into());

    let snapshot = Repository::snapshot(&worktree, &base).await?;

    let upstream = Repository::tracking(&worktree).await?;

    self.log.commit(|state| {
      let events = state
        .threads()
        .iter()
        .filter(|(_, thread)| thread.worktree == worktree && thread.is_open())
        .flat_map(|(id, thread)| {
          let moved = fork.as_ref().filter(|fork| {
            thread.worktree_state == WorktreeState::Ready
              && thread.base.as_ref() != Some(*fork)
          });

          let own = moved.or(thread.base.as_ref());

          let files = if own.is_none_or(|own| *own == base) {
            &snapshot.changes
          } else {
            &thread.changes
          };

          let requested = moved.map(|fork| Event::WorktreeRequested {
            request: WorktreeRequest {
              base: Some(fork.clone()),
              ..WorktreeRequest::default()
            },
            thread: *id,
          });

          let branched = (thread.branch != branch || thread.remote != remote)
            .then(|| Event::WorktreeBranched {
              branch: branch.clone(),
              remote: remote.clone(),
              thread: *id,
            });

          let changed = (thread.changes != *files
            || thread.uncommitted != snapshot.dirty)
            .then(|| Event::WorktreeChanged {
              files: files.clone(),
              thread: *id,
              uncommitted: snapshot.dirty,
            });

          let tracked =
            (thread.upstream != upstream).then_some(Event::UpstreamChanged {
              thread: *id,
              upstream,
            });

          branched
            .into_iter()
            .chain(requested)
            .chain(tracked)
            .chain(changed)
        });

      Ok(Commit::new().events(events))
    })?;

    Ok(Some((worktree, base, snapshot)))
  }

  pub(crate) async fn refresh(
    &self,
    thread: ThreadId,
  ) -> Result<Option<(Utf8PathBuf, String, Snapshot)>> {
    self.read(thread, false).await
  }

  pub(crate) async fn released(&self, worktree: &Utf8Path) {
    self
      .leases
      .subscribe()
      .wait_for(|leases| !leases.contains(worktree))
      .await
      .ok();
  }

  pub(crate) async fn remove(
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

  pub(crate) async fn reserve(&self, worktree: &Utf8Path) -> Lease {
    loop {
      if let Some(lease) = Lease::new(&self.reserved, worktree) {
        return lease;
      }

      self
        .reserved
        .subscribe()
        .wait_for(|reserved| !reserved.contains(worktree))
        .await
        .ok();
    }
  }

  pub(crate) async fn restore(&self, id: ThreadId, checkpoint: &str) -> Result {
    let lease = self.lease(id).await?;

    let _changing = self.changing.lock().await;

    let path = lease.path();

    let owned = self
      .own(&self.log.read(), None, path)
      .context(error::WorktreeNotOwned { path })?;

    Repository::restore(&owned, checkpoint).await
  }

  async fn save(
    worktree: &Utf8Path,
    thread: ThreadId,
    name: &str,
  ) -> Result<String> {
    Repository::checkpoint(
      worktree,
      &format!("{}/{thread}/{name}", Self::CHECKPOINTS),
    )
    .await
  }

  async fn setup(
    &self,
    thread: ThreadId,
    owned: &Owned,
    root: &Utf8Path,
  ) -> Result<SetupOutcome> {
    let worktree = owned.path();

    let file = ProjectFile::load(worktree).await?;

    if !file.setup.is_empty() {
      self.log.append(Event::WorktreePlanned {
        commands: file.setup.iter().map(|command| command.0.clone()).collect(),
        thread,
      })?;
    }

    for path in file.clone {
      if let Err(error) = path.clone_into(worktree, root).await {
        eprintln!("error: {}", ErrorChain(&error));
      }
    }

    for command in file.setup {
      self.log.append(Event::WorktreeSetup {
        command: command.0.clone(),
        thread,
      })?;

      let outcome = command
        .run(worktree, root, self.cancelled(thread), |lines| {
          self.tail(thread, lines);
        })
        .await;

      self.tails.lock().unwrap().remove(&thread);

      if outcome? == SetupOutcome::Cancelled {
        return Ok(SetupOutcome::Cancelled);
      }
    }

    Ok(SetupOutcome::Finished)
  }

  pub(crate) fn shared(
    state: &State,
    thread: ThreadId,
    worktree: &Utf8Path,
  ) -> bool {
    state.threads().iter().any(|(other, open)| {
      *other != thread && open.is_open() && open.worktree == worktree
    })
  }

  fn size(path: &Path) -> u64 {
    let Ok(metadata) = std::fs::symlink_metadata(path) else {
      return 0;
    };

    if !metadata.is_dir() {
      return metadata.len();
    }

    std::fs::read_dir(path)
      .into_iter()
      .flatten()
      .flatten()
      .map(|entry| Self::size(&entry.path()))
      .sum()
  }

  fn stopped(state: &State, id: ThreadId) -> bool {
    state
      .threads()
      .get(&id)
      .is_some_and(|thread| match thread.worktree_state {
        WorktreeState::Cancelled | WorktreeState::Failed { .. } => true,
        WorktreeState::Adding
        | WorktreeState::Ready
        | WorktreeState::Removed
        | WorktreeState::Setup { .. } => false,
      })
  }

  pub(crate) async fn switched(&self, thread: ThreadId) -> Result {
    self.read(thread, true).await?;

    Ok(())
  }

  fn tail(&self, thread: ThreadId, lines: &[String]) {
    let mut tails = self.tails.lock().unwrap();

    let tail = tails.entry(thread).or_default();

    tail.extend(
      lines
        .iter()
        .map(|line| line.chars().take(Self::LINE).collect::<String>()),
    );

    tail.drain(..tail.len().saturating_sub(Self::TAIL));

    self.log.tail(SetupTail {
      lines: tail.clone(),
      thread,
    });
  }

  pub(crate) fn tails(&self) -> Vec<SetupTail> {
    self
      .tails
      .lock()
      .unwrap()
      .iter()
      .map(|(thread, lines)| SetupTail {
        lines: lines.clone(),
        thread: *thread,
      })
      .collect()
  }

  pub(crate) fn take(&self, worktree: &Utf8Path) -> Option<Lease> {
    Lease::new(&self.leases, worktree)
  }

  fn turn(&self, thread: ThreadId, id: RunId) -> Result<(String, String)> {
    let state = self.log.read();

    let run = state.run(id)?;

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

  async fn unsaved(
    worktree: &Utf8Path,
    keep: Keep,
  ) -> Result<Option<&'static str>> {
    if !worktree.exists() {
      return Ok(None);
    }

    if Repository::local(worktree, keep).await? {
      return Ok(Some("local changes"));
    }

    Repository::stranded(worktree).await
  }

  fn vacate(owned: &Owned) -> Result {
    let worktree = owned.path();

    if !worktree.exists() || worktree.join(".git").exists() {
      return Ok(());
    }

    std::fs::remove_dir(worktree)
      .or_else(|_| {
        std::fs::rename(
          worktree,
          worktree.with_added_extension(CommandId::generate().to_string()),
        )
      })
      .context(error::WorktreeLeftovers { path: worktree })
  }
}
