use super::*;

pub(crate) struct Worktrees {
  changing: tokio::sync::Mutex<()>,
  diffing: tokio::sync::Mutex<()>,
  leases: Arc<watch::Sender<BTreeSet<Utf8PathBuf>>>,
  log: Arc<Log>,
  root: Utf8PathBuf,
}

impl Worktrees {
  const BRANCHES: &str = "mikage/";

  const CHECKPOINTS: &str = "refs/mikage/checkpoints";

  const DIRECTORY: &str = "worktrees";

  async fn add(
    &self,
    repository: &Repository,
    branch: &str,
    worktree: &Utf8Path,
    base: Option<&str>,
    parent: Option<&Utf8Path>,
  ) -> Result<bool> {
    let _changing = self.changing.lock().await;

    Self::vacate(worktree)?;

    repository.clear_worktree(worktree).await?;

    if worktree.exists() {
      return Ok(false);
    }

    let base = match (base, parent) {
      (Some(base), _) => Some(base.to_owned()),
      (None, Some(parent)) => Some(Repository::head(parent).await?),
      (None, None) => None,
    };

    repository
      .add_worktree(worktree, branch, base.as_deref())
      .await?;

    Ok(true)
  }

  pub(crate) fn branch(thread: ThreadId) -> String {
    format!("{}{thread}", Self::BRANCHES)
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

  async fn delete(
    &self,
    repository: &Repository,
    lease: &Lease,
    keep: Keep,
  ) -> Result<Option<&'static str>> {
    let _changing = self.changing.lock().await;

    let worktree = lease.path();

    Self::vacate(worktree)?;

    if !worktree.exists() {
      repository.clear_worktree(worktree).await?;

      return Ok(None);
    }

    let unsaved = Self::unsaved(worktree, keep).await?;

    if unsaved.is_none() {
      let removed = repository.remove_worktree(lease).await;

      Self::vacate(worktree)?;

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
      WorktreeState::Failed { .. } | WorktreeState::Ready => {}
      WorktreeState::Adding
      | WorktreeState::Removed
      | WorktreeState::Setup { .. } => {
        let events = self
          .prepare(id, &thread, thread.base.as_deref(), None)
          .await?;

        self.log.commit(|_| Ok(Commit::new().events(events)))?;
      }
    }

    let thread = self.log.thread(id)?;

    if let WorktreeState::Failed { message } = thread.worktree_state {
      return error::WorktreeFailed { id, message }.fail();
    }

    Ok(thread)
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

  pub(crate) fn new(data: &Utf8Path, log: Arc<Log>) -> Self {
    Self {
      changing: tokio::sync::Mutex::default(),
      diffing: tokio::sync::Mutex::default(),
      leases: Arc::default(),
      log,
      root: data.join(Self::DIRECTORY),
    }
  }

  pub(crate) fn orphans(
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

  pub(crate) fn owns(branch: &str) -> bool {
    branch.starts_with(Self::BRANCHES)
  }

  pub(crate) fn path(&self, thread: ThreadId) -> Utf8PathBuf {
    self.root.join(thread.to_string())
  }

  pub(crate) async fn prepare(
    &self,
    id: ThreadId,
    thread: &Thread,
    base: Option<&str>,
    checkpoint: Option<&str>,
  ) -> Result<Vec<Event>> {
    let root = self.log.project(thread.project)?.root;

    let repository = Repository::open(&root).await?;

    let parent = match thread.parent {
      Some(parent) => Some(self.log.thread(parent)?.worktree)
        .filter(|parent| *parent != thread.worktree),
      None => None,
    };

    let branch = thread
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
      .unwrap_or_else(|| Self::branch(id));

    let fresh = self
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

  pub(crate) async fn refresh(
    &self,
    thread: ThreadId,
  ) -> Result<Option<(Utf8PathBuf, String, Snapshot)>> {
    let _diffing = self.diffing.lock().await;

    let worktree = self.log.thread(thread)?.worktree;

    let base = self
      .log
      .read()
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

    self.log.commit(|state| {
      let events = state
        .threads()
        .iter()
        .filter(|(_, thread)| thread.worktree == worktree && thread.is_open())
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

      Ok(Commit::new().events(events))
    })?;

    Ok(Some((worktree, base, snapshot)))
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
      self.log.append(Event::WorktreeSetup {
        command: command.0.clone(),
        thread,
      })?;

      command.run(worktree, root).await?;
    }

    Ok(())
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

  pub(crate) fn size(path: &Path) -> u64 {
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

  fn take(&self, worktree: &Utf8Path) -> Option<Lease> {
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

  pub(crate) async fn unsaved(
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

  fn vacate(worktree: &Utf8Path) -> Result {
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
