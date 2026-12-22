use {
  super::*,
  gix::{
    ObjectId,
    bstr::{BString, ByteSlice},
    dir::entry::{Kind, Status},
    objs::tree::EntryKind,
    refs::transaction::{Change, PreviousValue, RefEdit, RefLog},
    status::{
      UntrackedFiles, index_worktree,
      plumbing::index_as_worktree::{self, EntryStatus},
      tree_index::TrackRenames,
    },
  },
  std::io::Read,
  tokio::process::Command,
};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Repository {
  root: Utf8PathBuf,
}

impl Repository {
  const DIFF: [&str; 5] = [
    "diff",
    "--no-renames",
    "--no-color",
    "--no-ext-diff",
    "--submodule=short",
  ];

  const DIFF_BYTES: usize = 8 << 20;

  const FILE_PATCH_BYTES: usize = 1 << 20;

  const INITIALIZING: &str = "initializing";

  const PATCH_BYTES: usize = 64 * 1024;

  pub(crate) async fn add_worktree(
    &self,
    path: &Utf8Path,
    branch: &str,
    base: Option<&str>,
  ) -> Result<Worktree> {
    let reference = format!("refs/heads/{branch}");

    let exists = Self::blocking(&self.root, move |repository, path| {
      Ok(
        repository
          .try_find_reference(reference.as_str())
          .context(error::RepositoryRead { path })?
          .is_some(),
      )
    })
    .await?;

    let mut args =
      vec!["worktree", "add", "--lock", "--reason", Self::INITIALIZING];

    if exists {
      args.extend([path.as_str(), branch]);
    } else {
      args.extend(["-b", branch, path.as_str()]);
      args.extend(base);
    }

    Self::git(&self.root, &args).await?;

    Ok(Worktree {
      branch: branch.into(),
      path: path.into(),
    })
  }

  pub(crate) async fn ahead(&self, base: &str, head: &str) -> Result<u64> {
    let count = Self::git(
      &self.root,
      &["rev-list", "--count", &format!("{base}..{head}")],
    )
    .await?;

    Ok(count.trim().parse().unwrap_or_default())
  }

  fn blob(
    repository: &gix::Repository,
    path: &Utf8Path,
    pipeline: &mut gix::filter::Pipeline,
    index: &gix::index::State,
    entry: &BString,
    previous: Option<gix::index::entry::Mode>,
  ) -> Result<Option<(EntryKind, ObjectId)>> {
    let file = repository
      .workdir_path(entry)
      .context(error::RepositoryBare { path })?;

    let metadata = match std::fs::symlink_metadata(&file) {
      Err(error)
        if matches!(
          error.kind(),
          io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
        ) =>
      {
        return Ok(None);
      }
      result => result.context(error::WorktreeFile { path: &file })?,
    };

    let write = |data: &[u8]| {
      repository
        .write_blob(data)
        .map(gix::Id::detach)
        .context(error::RepositoryWrite { path })
    };

    if metadata.is_symlink() {
      let target = std::fs::read_link(&file)
        .context(error::WorktreeFile { path: &file })?;

      return Ok(Some((
        EntryKind::Link,
        write(
          gix::path::into_bstr(target)
            .context(error::RepositoryRead { path })?
            .as_bytes(),
        )?,
      )));
    }

    if !metadata.is_file() {
      return Ok(None);
    }

    let executable = if repository
      .filesystem_options()
      .context(error::RepositoryRead { path })?
      .executable_bit
    {
      metadata.permissions().mode() & 0o100 != 0
    } else {
      previous
        .is_some_and(|mode| mode == gix::index::entry::Mode::FILE_EXECUTABLE)
    };

    let reader = std::fs::File::open(&file)
      .context(error::WorktreeFile { path: &file })?;

    let mut data = Vec::new();

    pipeline
      .convert_to_git(
        reader,
        &gix::path::from_bstr(entry.as_bstr())
          .context(error::RepositoryRead { path })?,
        index,
      )
      .context(error::RepositoryRead { path })?
      .read_to_end(&mut data)
      .context(error::WorktreeFile { path: &file })?;

    Ok(Some((
      if executable {
        EntryKind::BlobExecutable
      } else {
        EntryKind::Blob
      },
      write(&data)?,
    )))
  }

  async fn blocking<T: Send + 'static>(
    path: &Utf8Path,
    f: impl FnOnce(&gix::Repository, &Utf8Path) -> Result<T> + Send + 'static,
  ) -> Result<T> {
    let path = path.to_owned();

    tokio::task::spawn_blocking(move || {
      f(
        &gix::open(path.as_std_path())
          .context(error::RepositoryOpen { path: &path })?,
        &path,
      )
    })
    .await
    .context(error::RepositoryTask)?
  }

  pub(crate) async fn branch(path: &Utf8Path) -> Result<Option<String>> {
    Self::blocking(path, |repository, path| {
      Ok(
        repository
          .head_name()
          .context(error::RepositoryRead { path })?
          .map(|name| name.shorten().to_string()),
      )
    })
    .await
  }

  pub(crate) async fn branches(&self) -> Result<(Vec<String>, Option<String>)> {
    let refs = Self::git(
      &self.root,
      &[
        "for-each-ref",
        "--sort=-committerdate",
        "--format=%(refname:lstrip=2)",
        "refs/heads",
        "refs/remotes",
      ],
    )
    .await?;

    let branches = refs
      .lines()
      .filter(|branch| {
        !branch.starts_with("mikage/") && !branch.ends_with("/HEAD")
      })
      .map(str::to_owned)
      .collect();

    Ok((branches, Self::branch(&self.root).await?))
  }

  fn cap(chunk: &[u8], budget: &mut usize) -> (String, bool) {
    let header = chunk
      .windows(3)
      .position(|window| window == b"\n@@")
      .map_or(chunk.len(), |index| index + 1);

    let end = if chunk.len() <= Self::FILE_PATCH_BYTES {
      chunk.len()
    } else {
      chunk[..Self::FILE_PATCH_BYTES]
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(0, |index| index + 1)
        .max(header)
    };

    let text = |end: usize| {
      let patch = String::from_utf8(chunk[..end].to_vec()).unwrap_or_default();
      let size = serde_json::to_string(&patch).unwrap().len();
      (patch, size)
    };

    let (patch, size) = text(end);

    let (end, patch, size) = if size <= *budget {
      (end, patch, size)
    } else {
      let (patch, size) = text(header);
      (header, patch, size)
    };

    *budget = budget.saturating_sub(size);

    (patch, end < chunk.len())
  }

  pub(crate) async fn changes(
    path: &Utf8Path,
    from: &str,
    to: &str,
  ) -> Result<Vec<FileChange>> {
    let (from, to) = (from.to_owned(), to.to_owned());

    Self::blocking(path, move |repository, path| {
      Self::count(
        repository,
        path,
        &Self::peel(repository, path, &from)?,
        &Self::peel(repository, path, &to)?,
      )
    })
    .await
  }

  pub(crate) async fn checkpoint(
    path: &Utf8Path,
    reference: &str,
  ) -> Result<String> {
    let reference = reference.to_owned();

    Self::blocking(path, move |repository, path| {
      let (tree, _) = Self::tree(repository, path)?;

      let parent = repository
        .head_id()
        .context(error::RepositoryRead { path })?
        .detach();

      let signature = gix::actor::Signature {
        email: "mikage@localhost".into(),
        name: "mikage".into(),
        time: gix::date::Time::now_local_or_utc(),
      };

      let commit = repository
        .write_object(gix::objs::Commit {
          author: signature.clone(),
          committer: signature,
          encoding: None,
          extra_headers: Vec::new(),
          message: format!("{reference}\n").into(),
          parents: std::iter::once(parent).collect(),
          tree,
        })
        .context(error::RepositoryWrite { path })?
        .detach();

      repository
        .reference(reference.as_str(), commit, PreviousValue::Any, "")
        .context(error::RepositoryWrite { path })?;

      Ok(commit.to_string())
    })
    .await
  }

  pub(crate) async fn clear_worktree(&self, path: &Utf8Path) -> Result {
    let target = path.to_owned();

    let stale = Self::blocking(&self.root, move |repository, root| {
      let resolve = |path: &Path| {
        path
          .parent()
          .and_then(|parent| std::fs::canonicalize(parent).ok())
          .zip(path.file_name())
          .map_or_else(|| path.into(), |(parent, name)| parent.join(name))
      };

      let path = resolve(target.as_std_path());

      Ok(
        repository
          .worktrees()
          .context(error::RepositoryRead { path: root })?
          .into_iter()
          .filter(|worktree| {
            worktree.base().is_ok_and(|base| resolve(&base) == path)
          })
          .any(|worktree| {
            !path.exists()
              || worktree
                .lock_reason()
                .is_some_and(|reason| reason == Self::INITIALIZING)
          }),
      )
    })
    .await?;

    if stale {
      Self::git(
        &self.root,
        &["worktree", "remove", "--force", "--force", path.as_str()],
      )
      .await?;
    }

    Ok(())
  }

  pub(crate) async fn commit(lease: &Lease, message: &str) -> Result<String> {
    let path = lease.path();

    ensure! {
      Self::dirty(path).await?,
      error::NothingToCommit { path },
    }

    Self::git(path, &["add", "--all"]).await?;

    Self::git(path, &["commit", "--quiet", "--message", message]).await?;

    Self::head(path).await
  }

  pub(crate) async fn compare(
    path: &Utf8Path,
    from: &str,
    to: &str,
    ignore_whitespace: bool,
  ) -> Result<Vec<FileDiff>> {
    let revisions = [from, to];

    let changes = Self::numstat(path, &revisions, ignore_whitespace).await?;

    let unified = [
      Self::DIFF.as_slice(),
      Self::whitespace(ignore_whitespace),
      &revisions,
    ]
    .concat();

    let unified = Self::output(path, &unified).await?;

    let mut chunks = Vec::<Vec<u8>>::new();

    for line in unified.split_inclusive(|byte| *byte == b'\n') {
      match chunks.last_mut() {
        Some(chunk)
          if !line.starts_with(b"diff --git ") || chunk.starts_with(line) =>
        {
          chunk.extend_from_slice(line);
        }
        _ => chunks.push(line.to_vec()),
      }
    }

    let mut budget = Self::DIFF_BYTES;

    Ok(
      changes
        .into_iter()
        .zip(chunks.into_iter().map(Some).chain(std::iter::repeat(None)))
        .map(|(change, chunk)| {
          let (capped, truncated) =
            Self::cap(chunk.as_deref().unwrap_or_default(), &mut budget);

          FileDiff {
            additions: change.additions,
            deletions: change.deletions,
            patch: capped,
            path: change.path,
            truncated,
          }
        })
        .collect(),
    )
  }

  fn count(
    repository: &gix::Repository,
    path: &Utf8Path,
    from: &gix::Tree,
    to: &gix::Tree,
  ) -> Result<Vec<FileChange>> {
    let mut cache = repository
      .diff_resource_cache_for_tree_diff()
      .context(error::RepositoryRead { path })?;

    let mut changes = Vec::new();

    from
      .changes()
      .context(error::RepositoryRead { path })?
      .options(|options| {
        options.track_path().track_rewrites(None);
      })
      .for_each_to_obtain_tree(to, |change| {
        let (location, old, new) = match change {
          gix::object::tree::diff::Change::Addition {
            location,
            entry_mode,
            id,
            ..
          } => (location, None, Some((entry_mode, id.detach()))),
          gix::object::tree::diff::Change::Deletion {
            location,
            entry_mode,
            id,
            ..
          } => (location, Some((entry_mode, id.detach())), None),
          gix::object::tree::diff::Change::Modification {
            location,
            previous_entry_mode,
            previous_id,
            entry_mode,
            id,
          } => (
            location,
            Some((previous_entry_mode, previous_id.detach())),
            Some((entry_mode, id.detach())),
          ),
          gix::object::tree::diff::Change::Rewrite { .. } => {
            return Ok(std::ops::ControlFlow::Continue(()));
          }
        };

        let old = old.filter(|(mode, _)| !mode.is_tree());

        let new = new.filter(|(mode, _)| !mode.is_tree());

        if old.is_none() && new.is_none() {
          return Ok(std::ops::ControlFlow::Continue(()));
        }

        changes.push((location.to_owned(), old, new));

        Ok(std::ops::ControlFlow::Continue(()))
      })
      .context(error::RepositoryRead { path })?;

    changes.sort_by(|(a, _, _), (b, _, _)| a.cmp(b));

    changes
      .into_iter()
      .map(|(location, old, new)| {
        let (additions, deletions) = Self::lines(
          repository,
          path,
          &mut cache,
          location.as_bstr(),
          old,
          new,
        )?;

        Ok(FileChange {
          additions,
          deletions,
          path: String::from_utf8(location.into()).context(error::PathUtf8)?,
        })
      })
      .collect()
  }

  pub(crate) async fn default_branch(&self) -> Result<String> {
    if let Some(remote) = self.remote().await?
      && let Ok(head) = Self::git(
        &self.root,
        &[
          "symbolic-ref",
          "--quiet",
          &format!("refs/remotes/{remote}/HEAD"),
        ],
      )
      .await
    {
      return Ok(head.trim().into());
    }

    Self::head(&self.root).await
  }

  pub(crate) async fn delete_branch(&self, branch: &str) -> Result {
    Self::git(&self.root, &["branch", "--quiet", "-D", branch]).await?;

    Ok(())
  }

  pub(crate) async fn delete_refs(&self, prefix: &str) -> Result {
    let prefix = format!("{prefix}/");

    Self::blocking(&self.root, move |repository, path| {
      let references = repository
        .references()
        .context(error::RepositoryRead { path })?;

      let edits = references
        .prefixed(prefix.as_bytes().as_bstr())
        .context(error::RepositoryRead { path })?
        .map(|reference| {
          Ok(RefEdit {
            change: Change::Delete {
              expected: PreviousValue::Any,
              log: RefLog::AndReference,
            },
            deref: false,
            name: reference
              .map_err(gix::Error::from_error)
              .context(error::RepositoryRead { path })?
              .detach()
              .name,
          })
        })
        .collect::<Result<Vec<RefEdit>>>()?;

      repository
        .edit_references(edits)
        .context(error::RepositoryWrite { path })?;

      Ok(())
    })
    .await
  }

  pub(crate) async fn dirty(path: &Utf8Path) -> Result<bool> {
    Self::blocking(path, |repository, path| {
      Ok(!Self::status(repository, path)?.is_empty())
    })
    .await
  }

  pub(crate) async fn discover(path: &Utf8Path) -> Result<Self> {
    let path = path.to_owned();

    tokio::task::spawn_blocking(move || {
      Self::top(
        &gix::discover(&path).context(error::RepositoryOpen { path: &path })?,
        &path,
      )
    })
    .await
    .context(error::RepositoryTask)?
  }

  pub(crate) async fn files(&self) -> Result<Vec<String>> {
    let output = Self::output(
      &self.root,
      &[
        "ls-files",
        "--cached",
        "--others",
        "--exclude-standard",
        "-z",
      ],
    )
    .await?;

    let mut files = output
      .split(|byte| *byte == 0)
      .filter(|file| !file.is_empty())
      .filter_map(|file| str::from_utf8(file).ok())
      .map(str::to_owned)
      .collect::<Vec<String>>();

    files.sort();

    files.dedup();

    Ok(files)
  }

  async fn git(dir: &Utf8Path, args: &[&str]) -> Result<String> {
    let command = args.join(" ");

    String::from_utf8(Self::output(dir, args).await?)
      .context(error::GitUtf8 { command: &command })
  }

  pub(crate) async fn head(path: &Utf8Path) -> Result<String> {
    Self::blocking(path, |repository, path| {
      Ok(
        repository
          .head_id()
          .context(error::RepositoryRead { path })?
          .to_string(),
      )
    })
    .await
  }

  pub(crate) async fn init(root: &Utf8Path) -> Result<Self> {
    if Self::head(root).await.is_err() {
      tokio::fs::create_dir_all(root)
        .await
        .context(error::DataDirectory { path: root })?;

      Self::git(root, &["init", "-q"]).await?;

      Self::git(
        root,
        &[
          "-c",
          "user.name=mikage",
          "-c",
          "user.email=mikage@localhost",
          "-c",
          "commit.gpgsign=false",
          "commit",
          "-q",
          "--allow-empty",
          "-m",
          "Start",
        ],
      )
      .await?;
    }

    Self::open(root).await
  }

  fn lines(
    repository: &gix::Repository,
    path: &Utf8Path,
    cache: &mut gix::diff::blob::Platform,
    location: &gix::bstr::BStr,
    old: Option<(gix::objs::tree::EntryMode, ObjectId)>,
    new: Option<(gix::objs::tree::EntryMode, ObjectId)>,
  ) -> Result<(u64, u64)> {
    let commit = |side: Option<(gix::objs::tree::EntryMode, ObjectId)>| {
      side.is_some_and(|(mode, _)| mode.is_commit())
    };

    if old.is_some() && new.is_some() && commit(old) != commit(new) {
      let (additions, _) =
        Self::lines(repository, path, cache, location, None, new)?;

      let (_, deletions) =
        Self::lines(repository, path, cache, location, old, None)?;

      return Ok((additions, deletions));
    }

    if commit(old) || commit(new) {
      return Ok((u64::from(new.is_some()), u64::from(old.is_some())));
    }

    let kind = old.or(new).map_or(EntryKind::Blob, |(mode, _)| mode.kind());

    for (side, resource) in [
      (old, gix::diff::blob::ResourceKind::OldOrSource),
      (new, gix::diff::blob::ResourceKind::NewOrDestination),
    ] {
      cache
        .set_resource(
          side.map(|(_, id)| id),
          side.map_or(kind, |(mode, _)| mode.kind()),
          location,
          resource,
          &repository.objects,
        )
        .map_err(gix::Error::from)
        .context(error::RepositoryRead { path })?;
    }

    let counts = gix::object::blob::diff::Platform {
      resource_cache: cache,
    }
    .line_counts()
    .context(error::RepositoryRead { path })?;

    cache.clear_resource_cache_keep_allocation();

    Ok(counts.map_or((0, 0), |counts| {
      (u64::from(counts.insertions), u64::from(counts.removals))
    }))
  }

  pub(crate) async fn linked(path: &Utf8Path) -> Result<Self> {
    let common = Self::git(
      path,
      &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )
    .await?;

    let common = Utf8PathBuf::from(common.trim());

    Self::open(common.parent().unwrap_or(&common)).await
  }

  pub(crate) async fn local(path: &Utf8Path, keep: Keep) -> Result<bool> {
    let output = Self::output(
      path,
      &[
        "status",
        "--porcelain=v1",
        "-z",
        "--no-renames",
        "--ignored",
        "--untracked-files=normal",
      ],
    )
    .await?;

    Ok(
      output
        .split(|byte| *byte == 0)
        .filter_map(|entry| entry.split_at_checked(3))
        .any(|(code, path)| match (keep, &code[..2]) {
          (_, b"!!") => {
            keep == Keep::Any
              && !path
                .split(|byte| *byte == b'/')
                .any(|component| component == b"node_modules")
          }
          (Keep::Tracked, b"??") => false,
          _ => true,
        }),
    )
  }

  pub(crate) async fn merge_base(
    path: &Utf8Path,
    base: &str,
  ) -> Result<String> {
    Self::git(path, &["merge-base", "--end-of-options", base, "HEAD"])
      .await
      .ok()
      .map(|commit| commit.trim_end().to_owned())
      .context(error::MergeBaseNotFound { base })
  }

  pub(crate) async fn merged(&self, base: &str, branch: &str) -> Result<bool> {
    let tree =
      Self::git(&self.root, &["rev-parse", &format!("{base}^{{tree}}")])
        .await?;

    let Ok(merged) =
      Self::git(&self.root, &["merge-tree", "--write-tree", base, branch])
        .await
    else {
      return Ok(false);
    };

    Ok(merged.lines().next() == tree.lines().next())
  }

  async fn numstat(
    worktree: &Utf8Path,
    revisions: &[&str],
    ignore_whitespace: bool,
  ) -> Result<Vec<FileChange>> {
    let numstat = [
      Self::DIFF.as_slice(),
      Self::whitespace(ignore_whitespace),
      &["--numstat", "-z"],
      revisions,
    ]
    .concat();

    let numstat = Self::output(worktree, &numstat).await?;

    let count = |count: &[u8]| {
      str::from_utf8(count)
        .ok()
        .and_then(|count| count.parse::<u64>().ok())
        .unwrap_or_default()
    };

    numstat
      .split(|byte| *byte == 0)
      .filter(|record| !record.is_empty())
      .map(|record| {
        let mut fields = record.splitn(3, |byte| *byte == b'\t');

        let additions = count(fields.next().unwrap_or_default());

        let deletions = count(fields.next().unwrap_or_default());

        let path = fields.next().unwrap_or_default().to_vec();

        Ok(FileChange {
          additions,
          deletions,
          path: String::from_utf8(path).context(error::GitUtf8 {
            command: "diff --numstat",
          })?,
        })
      })
      .collect()
  }

  pub(crate) async fn open(path: &Utf8Path) -> Result<Self> {
    Self::blocking(path, Self::top).await
  }

  async fn output(dir: &Utf8Path, args: &[&str]) -> Result<Vec<u8>> {
    let command = args.join(" ");

    let output = Command::new("git")
      .arg("-C")
      .arg(dir)
      .args(args)
      .env("GIT_CEILING_DIRECTORIES", dir.parent().unwrap_or(dir))
      .env("GIT_TERMINAL_PROMPT", "0")
      .output_shared()
      .await
      .context(error::GitInvoke { command: &command })?;

    ensure! {
      output.status.success(),
      error::GitStatus {
        command: &command,
        stderr: String::from_utf8(output.stderr)
          .context(error::GitUtf8 { command: &command })?
          .trim_end(),
      },
    }

    Ok(output.stdout)
  }

  async fn patch(dir: &Utf8Path, args: &[&str]) -> Result<Option<String>> {
    let output = Self::output(dir, &[&Self::DIFF[..], args].concat()).await?;

    let output = &output[..output.len().min(Self::PATCH_BYTES)];

    Ok(match str::from_utf8(output) {
      Ok(patch) => Some(patch.into()),
      Err(error) if error.error_len().is_none() => {
        str::from_utf8(&output[..error.valid_up_to()])
          .ok()
          .map(Into::into)
      }
      Err(_) => None,
    })
  }

  fn peel<'repository>(
    repository: &'repository gix::Repository,
    path: &Utf8Path,
    revision: &str,
  ) -> Result<gix::Tree<'repository>> {
    repository
      .rev_parse_single(revision)
      .and_then(|id| id.object())
      .and_then(gix::Object::peel_to_tree)
      .context(error::RepositoryRead { path })
  }

  pub(crate) async fn push(
    path: &Utf8Path,
    remote: &str,
    timeout: Duration,
  ) -> Result {
    tokio::time::timeout(
      timeout,
      Self::git(path, &["push", "--quiet", "--set-upstream", remote, "HEAD"]),
    )
    .await
    .ok()
    .context(error::Timeout {
      command: "git push",
      timeout,
    })??;

    Ok(())
  }

  pub(crate) async fn remote(&self) -> Result<Option<String>> {
    Self::blocking(&self.root, |repository, _| {
      let remotes = repository.remote_names();

      Ok(
        remotes
          .iter()
          .find(|remote| *remote == "origin")
          .or(remotes.first())
          .map(ToString::to_string),
      )
    })
    .await
  }

  pub(crate) async fn remove_worktree(&self, lease: &Lease) -> Result {
    Self::git(
      &self.root,
      &["worktree", "remove", "--force", lease.path().as_str()],
    )
    .await?;

    Ok(())
  }

  pub(crate) async fn resolve(&self, base: &str) -> Result<String> {
    let revision = format!("{base}^{{commit}}");

    Self::blocking(&self.root, move |repository, _| {
      Ok(
        repository
          .rev_parse_single(revision.as_str())
          .ok()
          .map(|id| id.to_string()),
      )
    })
    .await?
    .context(error::BaseNotFound { base })
  }

  pub(crate) async fn restore(lease: &Lease, checkpoint: &str) -> Result {
    let path = lease.path();

    Self::git(path, &["read-tree", "--reset", "-u", checkpoint]).await?;

    Self::git(path, &["clean", "--force", "-d", "--quiet"]).await?;

    Self::git(path, &["reset", "--quiet"]).await?;

    Ok(())
  }

  pub(crate) fn root(&self) -> &Utf8Path {
    &self.root
  }

  pub(crate) async fn snapshot(
    path: &Utf8Path,
    base: &str,
  ) -> Result<Snapshot> {
    let base = base.to_owned();

    Self::blocking(path, move |repository, path| {
      let (tree, dirty) = Self::tree(repository, path)?;

      let changes = Self::count(
        repository,
        path,
        &Self::peel(repository, path, &base)?,
        &repository
          .find_tree(tree)
          .context(error::RepositoryRead { path })?,
      )?;

      Ok(Snapshot {
        changes,
        dirty,
        tree: tree.to_string(),
      })
    })
    .await
  }

  pub(crate) async fn stage(lease: &Lease) -> Result {
    Self::git(lease.path(), &["add", "--all"]).await?;

    Ok(())
  }

  pub(crate) async fn staged(
    path: &Utf8Path,
  ) -> Result<(String, Option<String>)> {
    Ok((
      Self::git(path, &["diff", "--cached", "--stat"]).await?,
      Self::patch(path, &["--cached"]).await?,
    ))
  }

  fn status(
    repository: &gix::Repository,
    path: &Utf8Path,
  ) -> Result<Vec<gix::status::Item>> {
    repository
      .status(gix::progress::Discard)
      .context(error::RepositoryRead { path })?
      .untracked_files(UntrackedFiles::Files)
      .tree_index_track_renames(TrackRenames::Disabled)
      .index_worktree_rewrites(None)
      .into_iter(Vec::new())
      .context(error::RepositoryRead { path })?
      .collect::<gix::Result<Vec<gix::status::Item>>>()
      .context(error::RepositoryRead { path })
  }

  pub(crate) async fn stranded(
    path: &Utf8Path,
  ) -> Result<Option<&'static str>> {
    let commits = Self::git(
      path,
      &[
        "rev-list",
        "--max-count=1",
        "HEAD",
        "--not",
        "--branches",
        "--remotes",
        "--tags",
      ],
    )
    .await?;

    if !commits.is_empty() {
      return Ok(Some("commits on no branch"));
    }

    let mut submodules = Self::submodules(path).await?;

    while let Some(submodule) = submodules.pop() {
      let commits = Self::git(
        &submodule,
        &[
          "rev-list",
          "--max-count=1",
          "HEAD",
          "--branches",
          "--not",
          "--remotes",
        ],
      )
      .await?;

      if !commits.is_empty() {
        return Ok(Some("unpushed submodule commits"));
      }

      submodules.extend(Self::submodules(&submodule).await?);
    }

    Ok(None)
  }

  async fn submodules(path: &Utf8Path) -> Result<Vec<Utf8PathBuf>> {
    Self::blocking(path, |repository, path| {
      let index = repository
        .index_or_empty()
        .context(error::RepositoryRead { path })?;

      Ok(
        index
          .entries()
          .iter()
          .filter(|entry| entry.mode == gix::index::entry::Mode::COMMIT)
          .filter_map(|entry| str::from_utf8(entry.path(&index)).ok())
          .map(|submodule| path.join(submodule))
          .filter(|submodule| submodule.join(".git").exists())
          .collect(),
      )
    })
    .await
  }

  pub(crate) async fn summary(
    path: &Utf8Path,
    base: &str,
  ) -> Result<(String, String, Option<String>)> {
    Ok((
      Self::git(path, &["log", "--oneline", &format!("{base}..HEAD")]).await?,
      Self::git(path, &["diff", "--stat", base, "HEAD"]).await?,
      Self::patch(path, &[base, "HEAD"]).await?,
    ))
  }

  fn top(repository: &gix::Repository, path: &Utf8Path) -> Result<Self> {
    let root = repository
      .workdir()
      .context(error::RepositoryBare { path })?;

    let root = std::fs::canonicalize(root)
      .context(error::RepositoryRoot { path: root })?;

    Ok(Self {
      root: Utf8PathBuf::try_from(root).context(error::RootUtf8)?,
    })
  }

  fn tree(
    repository: &gix::Repository,
    path: &Utf8Path,
  ) -> Result<(ObjectId, bool)> {
    let items = Self::status(repository, path)?;

    let (mut pipeline, index) = repository
      .filter_pipeline(None)
      .context(error::RepositoryRead { path })?;

    let mut entries = BTreeMap::<BString, Option<(EntryKind, ObjectId)>>::new();

    for item in &items {
      if let gix::status::Item::TreeIndex(change) = item {
        match change {
          gix::diff::index::Change::Addition {
            location,
            entry_mode,
            id,
            ..
          }
          | gix::diff::index::Change::Modification {
            location,
            entry_mode,
            id,
            ..
          } => {
            entries.insert(
              location.clone().into_owned(),
              entry_mode
                .to_tree_entry_mode()
                .map(|mode| (mode.kind(), id.clone().into_owned())),
            );
          }
          gix::diff::index::Change::Deletion { location, .. } => {
            entries.insert(location.clone().into_owned(), None);
          }
          gix::diff::index::Change::Rewrite { .. } => {}
        }
      }
    }

    for item in &items {
      match item {
        gix::status::Item::IndexWorktree(
          index_worktree::Item::Modification {
            entry,
            rela_path,
            status,
            ..
          },
        ) => match status {
          EntryStatus::Change(
            index_as_worktree::Change::SubmoduleModification(submodule),
          ) => {
            if let Some(head) = submodule.checked_out_head_id {
              entries
                .insert(rela_path.clone(), Some((EntryKind::Commit, head)));
            }
          }
          _ => {
            entries.insert(
              rela_path.clone(),
              Self::blob(
                repository,
                path,
                &mut pipeline,
                &index,
                rela_path,
                Some(entry.mode),
              )?,
            );
          }
        },
        gix::status::Item::IndexWorktree(
          index_worktree::Item::DirectoryContents { entry, .. },
        ) if entry.status == Status::Untracked => match entry.disk_kind {
          Some(Kind::File | Kind::Symlink) => {
            entries.insert(
              entry.rela_path.clone(),
              Self::blob(
                repository,
                path,
                &mut pipeline,
                &index,
                &entry.rela_path,
                None,
              )?,
            );
          }
          Some(Kind::Repository) => {
            if let Some(head) = repository
              .workdir_path(&entry.rela_path)
              .and_then(|nested| gix::open(nested).ok())
              .and_then(|nested| nested.head_id().ok().map(gix::Id::detach))
            {
              entries.insert(
                entry.rela_path.clone(),
                Some((EntryKind::Commit, head)),
              );
            }
          }
          _ => {}
        },
        _ => {}
      }
    }

    let mut editor = repository
      .edit_tree(
        repository
          .head_tree_id_or_empty()
          .context(error::RepositoryRead { path })?,
      )
      .context(error::RepositoryRead { path })?;

    for (location, _) in entries.iter().filter(|(_, entry)| entry.is_none()) {
      editor
        .remove(location)
        .context(error::RepositoryWrite { path })?;
    }

    for (location, (kind, id)) in entries
      .iter()
      .filter_map(|(location, entry)| Some((location, (*entry)?)))
    {
      editor
        .upsert(location, kind, id)
        .context(error::RepositoryWrite { path })?;
    }

    Ok((
      editor
        .write()
        .context(error::RepositoryWrite { path })?
        .detach(),
      !items.is_empty(),
    ))
  }

  pub(crate) async fn unlock_worktree(&self, path: &Utf8Path) -> Result {
    Self::git(&self.root, &["worktree", "unlock", path.as_str()]).await?;

    Ok(())
  }

  pub(crate) async fn url(path: &Utf8Path, remote: &str) -> Result<String> {
    Ok(
      Self::git(path, &["remote", "get-url", remote])
        .await?
        .trim()
        .to_owned(),
    )
  }

  fn whitespace(ignore: bool) -> &'static [&'static str] {
    if ignore { &["--ignore-all-space"] } else { &[] }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, indoc::indoc, std::process, tempfile::TempDir};

  struct Fixture {
    _dir: TempDir,
    path: Utf8PathBuf,
  }

  impl Fixture {
    fn git(&self, args: &[&str]) -> String {
      let output = process::Command::new("git")
        .arg("-C")
        .arg(&self.path)
        .args(args)
        .output()
        .unwrap();

      assert!(output.status.success());

      String::from_utf8(output.stdout).unwrap()
    }

    fn new() -> Self {
      let dir = TempDir::new().unwrap();

      let path =
        Utf8PathBuf::try_from(dir.path().canonicalize().unwrap()).unwrap();

      Self { _dir: dir, path }
    }

    fn repository() -> Self {
      let fixture = Self::new();

      fixture.git(&["init", "-q"]);

      fixture.git(&[
        "-c",
        "user.name=foo",
        "-c",
        "user.email=foo@bar",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "-q",
        "--allow-empty",
        "-m",
        "foo",
      ]);

      fixture
    }
  }

  #[tokio::test]
  async fn checkpoint() {
    let fixture = Fixture::repository();

    let commit = |message| {
      fixture.git(&[
        "-c",
        "user.name=foo",
        "-c",
        "user.email=foo@bar",
        "-c",
        "commit.gpgsign=false",
        "commit",
        "-q",
        "-a",
        "-m",
        message,
      ])
    };

    std::fs::write(fixture.path.join(".gitignore"), "qux\n").unwrap();

    std::fs::write(fixture.path.join("foo"), "a\n").unwrap();

    std::fs::write(fixture.path.join("corge"), "g\n").unwrap();

    fixture.git(&["add", "."]);

    commit("foo");

    std::fs::write(fixture.path.join("foo"), "b\n").unwrap();

    std::fs::remove_file(fixture.path.join("corge")).unwrap();

    std::fs::create_dir(fixture.path.join("bar")).unwrap();

    std::fs::write(fixture.path.join("bar/grault"), "c\n").unwrap();

    let checkpoint =
      Repository::checkpoint(&fixture.path, "refs/mikage/checkpoints/foo/bar")
        .await
        .unwrap();

    assert_eq!(
      fixture.git(&["rev-parse", "refs/mikage/checkpoints/foo/bar"]),
      format!("{checkpoint}\n"),
    );

    assert_eq!(
      fixture.git(&["ls-tree", "-r", "--name-only", &checkpoint]),
      ".gitignore\nbar/grault\nfoo\n",
    );

    assert_eq!(
      fixture.git(&["status", "--porcelain"]),
      " D corge\n M foo\n?? bar/\n",
    );

    std::fs::write(fixture.path.join("foo"), "d\n").unwrap();

    commit("bar");

    let head = fixture.git(&["rev-parse", "HEAD"]);

    std::fs::remove_dir_all(fixture.path.join("bar")).unwrap();

    std::fs::write(fixture.path.join("baz"), "e\n").unwrap();

    std::fs::write(fixture.path.join("qux"), "f\n").unwrap();

    Repository::restore(
      &Worktrees::new(&fixture.path).lease(&fixture.path).unwrap(),
      &checkpoint,
    )
    .await
    .unwrap();

    assert_eq!(
      std::fs::read_to_string(fixture.path.join("foo")).unwrap(),
      "b\n",
    );

    assert_eq!(
      std::fs::read_to_string(fixture.path.join("bar/grault")).unwrap(),
      "c\n",
    );

    assert!(!fixture.path.join("baz").exists());

    assert!(fixture.path.join("qux").exists());

    assert_eq!(fixture.git(&["rev-parse", "HEAD"]), head);

    assert_eq!(fixture.git(&["status", "--porcelain"]), " M foo\n?? bar/\n");

    Repository::discover(&fixture.path)
      .await
      .unwrap()
      .delete_refs("refs/mikage/checkpoints/foo")
      .await
      .unwrap();

    assert_eq!(fixture.git(&["for-each-ref", "refs/mikage"]), "");
  }

  #[tokio::test]
  async fn files() {
    let fixture = Fixture::repository();

    std::fs::write(fixture.path.join(".gitignore"), "baz\n").unwrap();

    std::fs::write(fixture.path.join("foo"), "").unwrap();

    std::fs::write(fixture.path.join("baz"), "").unwrap();

    std::fs::create_dir(fixture.path.join("bar")).unwrap();

    std::fs::write(fixture.path.join("bar/qux"), "").unwrap();

    fixture.git(&["add", "foo"]);

    assert_eq!(
      Repository::discover(&fixture.path)
        .await
        .unwrap()
        .files()
        .await
        .unwrap(),
      [".gitignore", "bar/qux", "foo"],
    );
  }

  #[tokio::test]
  async fn discover() {
    let fixture = Fixture::repository();

    let subdirectory = fixture.path.join("foo");

    std::fs::create_dir(&subdirectory).unwrap();

    assert_eq!(
      Repository::discover(&subdirectory).await.unwrap().root(),
      fixture.path,
    );
  }

  #[tokio::test]
  async fn open() {
    let fixture = Fixture::repository();

    let subdirectory = fixture.path.join("foo");

    std::fs::create_dir(&subdirectory).unwrap();

    std::fs::write(subdirectory.join("bar"), "").unwrap();

    assert_eq!(
      ErrorChain(&Repository::open(&subdirectory).await.unwrap_err())
        .to_string(),
      format!(
        "failed to open git repository: \"{subdirectory}\" does not appear to \
         be a git repository: Missing HEAD at \".git/HEAD\"",
      ),
    );

    assert_eq!(
      Repository::stage(
        &Worktrees::new(&fixture.path).lease(&subdirectory).unwrap()
      )
      .await
      .unwrap_err()
      .to_string(),
      "`git add --all` failed: fatal: not a git repository (or any of the \
       parent directories): .git",
    );
  }

  #[tokio::test]
  async fn discover_error() {
    let fixture = Fixture::new();

    assert_eq!(
      ErrorChain(&Repository::discover(&fixture.path).await.unwrap_err())
        .to_string(),
      format!(
        "failed to open git repository: Could not find a git repository in \"{}\" or in any of its parents",
        fixture.path,
      ),
    );
  }

  #[test]
  fn cap() {
    #[track_caller]
    fn case(chunk: &str, budget: usize, expected: &str, truncated: bool) {
      let mut remaining = budget;

      assert_eq!(
        Repository::cap(chunk.as_bytes(), &mut remaining),
        (expected.to_owned(), truncated),
      );

      assert_eq!(
        remaining,
        budget - serde_json::to_string(expected).unwrap().len(),
      );
    }

    let line = format!("{}\n", "a".repeat(1023));

    case("foo\n@@ bar\n", 15, "foo\n@@ bar\n", false);
    case("foo\n@@ bar\n", 14, "foo\n", true);
    case(
      &format!("foo\n@@\n{}", line.repeat(1024)),
      Repository::DIFF_BYTES,
      &format!("foo\n@@\n{}", line.repeat(1023)),
      true,
    );
    case(
      &format!("foo\n@@ {}\n", "a".repeat(1 << 20)),
      Repository::DIFF_BYTES,
      "foo\n",
      true,
    );
  }

  #[tokio::test]
  async fn commit_hook() {
    let fixture = Fixture::repository();

    for args in [
      ["config", "user.name", "foo"],
      ["config", "user.email", "foo@bar"],
      ["config", "commit.gpgsign", "false"],
    ] {
      fixture.git(&args);
    }

    let hook = fixture.path.join(".git/hooks/post-commit");

    let fifo = fixture.path.join(".git/foo");

    assert!(
      process::Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .unwrap()
        .success()
    );

    std::fs::write(&hook, "#!/bin/sh\ncat .git/foo &").unwrap();

    std::fs::set_permissions(&hook, PermissionsExt::from_mode(0o755)).unwrap();

    std::fs::write(fixture.path.join("bar"), "baz").unwrap();

    Repository::commit(
      &Worktrees::new(&fixture.path).lease(&fixture.path).unwrap(),
      "qux",
    )
    .await
    .unwrap();

    std::fs::write(fifo, "").unwrap();

    assert_eq!(fixture.git(&["log", "-1", "--format=%s"]), "qux\n");
  }

  #[tokio::test]
  async fn diff() {
    let fixture = Fixture::repository();

    std::fs::write(fixture.path.join("foo"), "a\nb\n").unwrap();

    fixture.git(&["add", "foo"]);

    fixture.git(&[
      "-c",
      "user.name=foo",
      "-c",
      "user.email=foo@bar",
      "-c",
      "commit.gpgsign=false",
      "commit",
      "-q",
      "-m",
      "bar",
    ]);

    let base = fixture.git(&["rev-parse", "HEAD"]);

    std::fs::write(fixture.path.join("foo"), "a\nc\n").unwrap();

    std::fs::write(fixture.path.join("bar"), "baz\n").unwrap();

    let snapshot = Repository::snapshot(&fixture.path, base.trim_end())
      .await
      .unwrap();

    assert_eq!(
      snapshot.changes,
      [
        FileChange {
          additions: 1,
          deletions: 0,
          path: "bar".into(),
        },
        FileChange {
          additions: 1,
          deletions: 1,
          path: "foo".into(),
        },
      ],
    );

    assert!(snapshot.dirty);

    let files = Repository::compare(
      &fixture.path,
      base.trim_end(),
      &snapshot.tree,
      false,
    )
    .await
    .unwrap();

    assert_eq!(
      files,
      [
        FileDiff {
          additions: 1,
          deletions: 0,
          patch: indoc! {"
            diff --git a/bar b/bar
            new file mode 100644
            index 0000000..7601807
            --- /dev/null
            +++ b/bar
            @@ -0,0 +1 @@
            +baz
          "}
          .into(),
          path: "bar".into(),
          truncated: false,
        },
        FileDiff {
          additions: 1,
          deletions: 1,
          patch: indoc! {"
            diff --git a/foo b/foo
            index 422c2b7..0f7bc76 100644
            --- a/foo
            +++ b/foo
            @@ -1,2 +1,2 @@
             a
            -b
            +c
          "}
          .into(),
          path: "foo".into(),
          truncated: false,
        },
      ],
    );

    assert_eq!(fixture.git(&["diff", "--cached", "--name-only"]), "");

    std::fs::remove_file(fixture.path.join("foo")).unwrap();

    std::os::unix::fs::symlink("bar", fixture.path.join("foo")).unwrap();

    std::fs::write(fixture.path.join("qux"), "baz\n").unwrap();

    let snapshot = Repository::snapshot(&fixture.path, base.trim_end())
      .await
      .unwrap();

    let files = Repository::compare(
      &fixture.path,
      base.trim_end(),
      &snapshot.tree,
      false,
    )
    .await
    .unwrap();

    assert_eq!(
      files
        .iter()
        .map(|file| {
          (
            file.path.as_str(),
            file
              .patch
              .lines()
              .filter(|line| line.starts_with("diff --git "))
              .collect(),
          )
        })
        .collect::<Vec<(&str, Vec<&str>)>>(),
      [
        ("bar", vec!["diff --git a/bar b/bar"]),
        ("foo", vec!["diff --git a/foo b/foo"; 2]),
        ("qux", vec!["diff --git a/qux b/qux"]),
      ],
    );
  }

  #[tokio::test]
  async fn diff_submodule() {
    let fixture = Fixture::repository();

    fixture.git(&["config", "diff.submodule", "log"]);

    let head = fixture.git(&["rev-parse", "HEAD"]);

    let submodule = format!("160000,{},bar", head.trim_end());

    fixture.git(&["update-index", "--add", "--cacheinfo", &submodule]);

    std::fs::write(fixture.path.join("foo"), "bar\n").unwrap();

    fixture.git(&["add", "foo"]);

    let tree = fixture.git(&["write-tree"]);

    let files = Repository::compare(
      &fixture.path,
      head.trim_end(),
      tree.trim_end(),
      false,
    )
    .await
    .unwrap();

    assert_eq!(
      files
        .iter()
        .map(|file| (file.path.as_str(), file.patch.lines().next().unwrap()))
        .collect::<Vec<(&str, &str)>>(),
      [
        ("bar", "diff --git a/bar b/bar"),
        ("foo", "diff --git a/foo b/foo"),
      ],
    );
  }

  #[tokio::test]
  async fn dirty() {
    let fixture = Fixture::repository();

    let foo = fixture.path.join("foo");

    std::fs::write(&foo, "bar").unwrap();

    fixture.git(&["add", "foo"]);

    std::fs::remove_file(&foo).unwrap();

    std::fs::write(&foo, "bar").unwrap();

    let index = std::fs::read(fixture.path.join(".git/index")).unwrap();

    assert!(Repository::dirty(&fixture.path).await.unwrap());

    assert_eq!(
      std::fs::read(fixture.path.join(".git/index")).unwrap(),
      index,
    );
  }

  #[tokio::test]
  async fn stranded() {
    let fixture = Fixture::repository();

    let other = Fixture::repository();

    for (key, value) in [
      ("user.name", "foo"),
      ("user.email", "foo@bar"),
      ("commit.gpgsign", "false"),
    ] {
      fixture.git(&["config", key, value]);
    }

    let stranded = || async {
      assert!(!Repository::dirty(&fixture.path).await.unwrap());
      Repository::stranded(&fixture.path).await.unwrap()
    };

    let commit = || fixture.git(&["commit", "-qm", "foo", "--allow-empty"]);

    commit();

    assert_eq!(stranded().await, None);

    fixture.git(&["switch", "-q", "--detach"]);

    assert_eq!(stranded().await, None);

    commit();

    assert_eq!(stranded().await, Some("commits on no branch"));

    fixture.git(&["switch", "-qc", "foo"]);

    fixture.git(&[
      "-c",
      "protocol.file.allow=always",
      "submodule",
      "--quiet",
      "add",
      other.path.as_str(),
      "bar",
    ]);

    commit();

    assert_eq!(stranded().await, None);

    fixture.git(&[
      "-C",
      "bar",
      "-c",
      "user.name=foo",
      "-c",
      "user.email=foo@bar",
      "-c",
      "commit.gpgsign=false",
      "commit",
      "-qm",
      "foo",
      "--allow-empty",
    ]);

    fixture.git(&["add", "bar"]);

    commit();

    assert_eq!(stranded().await, Some("unpushed submodule commits"));
  }

  #[tokio::test]
  async fn worktree() {
    let fixture = Fixture::repository();

    let repository = Repository::discover(&fixture.path).await.unwrap();

    let path = fixture.path.join("foo");

    let worktree = repository.add_worktree(&path, "bar", None).await.unwrap();

    assert_eq!(
      worktree,
      Worktree {
        branch: "bar".into(),
        path: path.clone(),
      },
    );

    assert_eq!(
      fixture.git(&["-C", "foo", "branch", "--show-current"]),
      "bar\n",
    );

    repository.unlock_worktree(&path).await.unwrap();

    repository
      .remove_worktree(&Worktrees::new(&path).lease(&path).unwrap())
      .await
      .unwrap();

    assert!(!path.exists());

    repository.add_worktree(&path, "bar", None).await.unwrap();

    repository.clear_worktree(&path).await.unwrap();

    assert!(!path.exists());

    repository.add_worktree(&path, "bar", None).await.unwrap();

    std::fs::remove_dir_all(&path).unwrap();

    repository.clear_worktree(&path).await.unwrap();

    repository.add_worktree(&path, "bar", None).await.unwrap();

    repository.unlock_worktree(&path).await.unwrap();

    fixture.git(&["worktree", "lock", "foo"]);

    repository.clear_worktree(&path).await.unwrap();

    assert!(path.exists());

    assert_eq!(
      fixture.git(&["-C", "foo", "branch", "--show-current"]),
      "bar\n",
    );
  }
}
