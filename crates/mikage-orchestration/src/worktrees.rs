use super::*;

pub(crate) struct Worktrees {
  changing: tokio::sync::Mutex<()>,
  leases: Arc<watch::Sender<BTreeSet<Utf8PathBuf>>>,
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

  pub(crate) async fn delete(
    &self,
    repository: &Repository,
    id: ThreadId,
    worktree: &Utf8Path,
  ) -> Result {
    let _changing = self.changing.lock().await;

    if !worktree.exists() {
      return repository.clear_worktree(worktree).await;
    }

    let unsaved = if Repository::dirty(worktree).await? {
      Some("uncommitted changes")
    } else {
      Repository::stranded(worktree).await?
    };

    if let Some(unsaved) = unsaved {
      eprintln!(
        "keeping worktree `{worktree}` of thread `{id}`: it has {unsaved}",
      );
      return Ok(());
    }

    repository.remove_worktree(worktree).await
  }

  pub(crate) async fn forget(
    repository: &Repository,
    thread: ThreadId,
  ) -> Result {
    repository
      .delete_refs(&format!("{}/{thread}", Self::CHECKPOINTS))
      .await
  }

  pub(crate) fn lease(&self, worktree: &Utf8Path) -> Option<Lease> {
    Lease::new(&self.leases, worktree)
  }

  pub(crate) fn leased(&self, worktree: &Utf8Path) -> bool {
    self.leases.borrow().contains(worktree)
  }

  pub(crate) fn new(data: &Utf8Path) -> Self {
    Self {
      changing: tokio::sync::Mutex::default(),
      leases: Arc::default(),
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
    worktree: &Utf8Path,
  ) -> Result {
    let _changing = self.changing.lock().await;

    repository.remove_worktree(worktree).await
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
}
