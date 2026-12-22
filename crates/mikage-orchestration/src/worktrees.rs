use super::*;

pub(crate) struct Worktrees {
  changing: tokio::sync::Mutex<()>,
  leases: Arc<watch::Sender<BTreeSet<Utf8PathBuf>>>,
  log: Arc<Log>,
  root: Utf8PathBuf,
}

impl Worktrees {
  const BRANCHES: &str = "mikage/";

  const CHECKPOINTS: &str = "refs/mikage/checkpoints";

  const DIRECTORY: &str = "worktrees";

  pub(crate) async fn add(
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
