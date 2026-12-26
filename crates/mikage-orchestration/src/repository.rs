use {
  super::*,
  gix::{
    ObjectId,
    bstr::{BString, ByteSlice},
    dir::entry::{Kind, Status},
    objs::tree::EntryKind,
    refs::{
      Category, TargetRef,
      transaction::{Change, PreviousValue, RefEdit, RefLog},
    },
    remote::Direction,
    state::InProgress,
    status::{
      UntrackedFiles, index_worktree,
      plumbing::index_as_worktree::{self, EntryStatus},
      tree_index::TrackRenames,
    },
  },
  std::io::{Read, Write},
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

  pub(crate) const LOCALE: (&str, &str) = ("LC_ALL", "C");

  const OVERWRITTEN: &str = "error: Your local changes to the following files \
                             would be overwritten by checkout:";

  const PATCH_BYTES: usize = 64 * 1024;

  pub(crate) const UNATTENDED: [(&str, &str); 4] = [
    ("GCM_INTERACTIVE", "never"),
    ("GIT_ASKPASS", ""),
    ("SSH_ASKPASS", "false"),
    ("SSH_ASKPASS_REQUIRE", "force"),
  ];

  pub(crate) async fn add_worktree(
    &self,
    owned: &Owned,
    branch: &str,
    base: Option<&str>,
  ) -> Result {
    let path = owned.path();

    let reference = format!("refs/heads/{branch}");

    let exists = Self::blocking(&self.root, move |repository| {
      Ok(repository.try_find_reference(reference.as_str())?.is_some())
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

    Ok(())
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
    pipeline: &mut gix::filter::Pipeline,
    index: &gix::index::State,
    entry: &BString,
    previous: Option<gix::index::entry::Mode>,
  ) -> Result<Option<(EntryKind, ObjectId)>> {
    let file = repository
      .workdir_path(entry)
      .context(error::RepositoryBare)?;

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

    let write = |data: &[u8]| repository.write_blob(data).map(gix::Id::detach);

    if metadata.is_symlink() {
      let target = std::fs::read_link(&file)
        .context(error::WorktreeFile { path: &file })?;

      return Ok(Some((
        EntryKind::Link,
        write(gix::path::into_bstr(target)?.as_bytes())?,
      )));
    }

    if !metadata.is_file() {
      return Ok(None);
    }

    let executable = if repository.filesystem_options()?.executable_bit {
      metadata.permissions().mode() & 0o100 != 0
    } else {
      previous
        .is_some_and(|mode| mode == gix::index::entry::Mode::FILE_EXECUTABLE)
    };

    let reader = std::fs::File::open(&file)
      .context(error::WorktreeFile { path: &file })?;

    let mut data = Vec::new();

    pipeline
      .convert_to_git(reader, &gix::path::from_bstr(entry.as_bstr())?, index)?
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
    f: impl FnOnce(&gix::Repository) -> Result<T> + Send + 'static,
  ) -> Result<T> {
    let path = path.to_owned();

    tokio::task::spawn_blocking(move || {
      let repository = gix::open(path.as_std_path())
        .context(error::RepositoryOpen { path: &path })?;

      f(&repository).context(error::Repository { path })
    })
    .await
    .context(error::RepositoryTask)?
  }

  pub(crate) async fn branch(path: &Utf8Path) -> Result<Option<String>> {
    Self::blocking(path, |repository| {
      Ok(
        repository
          .head_name()?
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
      .filter(|branch| !branch.ends_with("/HEAD"))
      .map(str::to_owned)
      .collect();

    Ok((branches, Self::branch(&self.root).await?))
  }

  fn cap(chunk: &[u8], budget: &mut usize) -> (String, bool) {
    let valid = chunk.utf8_chunks().next().map_or("", |chunk| chunk.valid());

    let header = valid.find("\n@@").map_or(valid.len(), |index| index + 1);

    let limit = valid.len().min(Self::FILE_PATCH_BYTES);

    let end = if limit == chunk.len() {
      limit
    } else {
      valid.as_bytes()[..limit]
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(0, |index| index + 1)
        .max(header)
    };

    let text = |end: usize| {
      let patch = valid[..end].to_owned();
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

    Self::blocking(path, move |repository| {
      Self::count(
        repository,
        &Self::peel(repository, &from)?,
        &Self::peel(repository, &to)?,
      )
    })
    .await
  }

  pub(crate) async fn checkpoint(
    path: &Utf8Path,
    reference: &str,
  ) -> Result<String> {
    let reference = reference.to_owned();

    Self::blocking(path, move |repository| {
      let (tree, _) = Self::tree(repository)?;

      let parent = repository.head_id()?.detach();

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
        })?
        .detach();

      repository.reference(
        reference.as_str(),
        commit,
        PreviousValue::Any,
        "",
      )?;

      Ok(commit.to_string())
    })
    .await
  }

  pub(crate) async fn clear_worktree(&self, owned: &Owned) -> Result {
    let path = owned.path();

    let target = path.to_owned();

    let stale = Self::blocking(&self.root, move |repository| {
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
          .worktrees()?
          .into_iter()
          .filter(|worktree| {
            worktree.base().is_ok_and(|base| resolve(&base) == path)
              && (!path.exists()
                || worktree
                  .lock_reason()
                  .is_some_and(|reason| reason == Self::INITIALIZING))
          })
          .map(|worktree| worktree.git_dir().to_owned())
          .collect::<Vec<PathBuf>>(),
      )
    })
    .await?;

    if stale.is_empty() {
      return Ok(());
    }

    let directories = std::iter::once(path.as_std_path())
      .chain(stale.iter().map(PathBuf::as_path));

    for directory in directories {
      match tokio::fs::remove_dir_all(directory).await {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        result => result.context(error::WorktreeClear { path })?,
      }
    }

    Ok(())
  }

  fn command(dir: &Utf8Path, args: &[&str]) -> Command {
    let mut command = Command::new(&*GIT);

    command
      .arg("-C")
      .arg(dir)
      .args(args)
      .env("GIT_CEILING_DIRECTORIES", dir.parent().unwrap_or(dir))
      .env("GIT_TERMINAL_PROMPT", "0")
      .envs([Self::LOCALE]);

    command
  }

  pub(crate) async fn commit(
    lease: &Lease,
    message: &str,
    files: Option<&[String]>,
  ) -> Result<String> {
    let path = lease.path();

    ensure! {
      Self::dirty(path, None).await?,
      error::NothingToCommit { path },
    }

    let index = Self::index(path).await?;

    let saved = tokio::fs::read(&index).await.ok();

    let committed = async {
      Self::stage(path, files, None).await?;

      let chosen = match files {
        Some(files) => Self::only(path, files).await?,
        None => Vec::new(),
      };

      let commit = ["commit", "--quiet", "--message", message]
        .into_iter()
        .chain(chosen.iter().map(String::as_str))
        .collect::<Vec<&str>>();

      Self::git(path, &commit).await
    }
    .await;

    if let Err(error) = committed {
      if let Some(saved) = saved
        && let Err(error) = Self::write_index(index.clone(), saved).await
      {
        eprintln!("error: failed to put back `{}`: {error}", index.display());
      }

      return Err(error);
    }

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
    from: &gix::Tree,
    to: &gix::Tree,
  ) -> Result<Vec<FileChange>> {
    let mut cache = repository.diff_resource_cache_for_tree_diff()?;

    let mut changes = Vec::new();

    from
      .changes()?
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
      })?;

    changes.sort_by(|(a, _, _), (b, _, _)| a.cmp(b));

    changes
      .into_iter()
      .map(|(location, old, new)| {
        let (additions, deletions) =
          Self::lines(repository, &mut cache, location.as_bstr(), old, new)?;

        Ok(FileChange {
          additions,
          deletions,
          path: String::from_utf8(location.into()).context(error::PathUtf8)?,
        })
      })
      .collect()
  }

  pub(crate) async fn default_branch(&self) -> Result<String> {
    match self.remote_head().await? {
      Some(head) => Ok(head),
      None => Self::head(&self.root).await,
    }
  }

  pub(crate) async fn delete_branch(&self, branch: &str) -> Result {
    Self::git(
      &self.root,
      &["branch", "--quiet", "-D", "--end-of-options", branch],
    )
    .await?;

    Ok(())
  }

  pub(crate) async fn delete_refs(&self, prefix: &str) -> Result {
    let prefix = format!("{prefix}/");

    Self::blocking(&self.root, move |repository| {
      let references = repository.references()?;

      let edits = references
        .prefixed(prefix.as_bytes().as_bstr())?
        .map(|reference| {
          Ok(RefEdit {
            change: Change::Delete {
              expected: PreviousValue::Any,
              log: RefLog::AndReference,
            },
            deref: false,
            name: reference.map_err(gix::Error::from_error)?.detach().name,
          })
        })
        .collect::<Result<Vec<RefEdit>>>()?;

      repository.edit_references(edits)?;

      Ok(())
    })
    .await
  }

  pub(crate) async fn dirty(
    path: &Utf8Path,
    files: Option<&[String]>,
  ) -> Result<bool> {
    let chosen = files.map_or_default(Self::pathspecs);

    Self::blocking(path, |repository| {
      Ok(!Self::status(repository, chosen)?.is_empty())
    })
    .await
  }

  pub(crate) async fn discover(path: &Utf8Path) -> Result<Self> {
    let path = path.to_owned();

    tokio::task::spawn_blocking(move || {
      let repository =
        gix::discover(&path).context(error::RepositoryOpen { path: &path })?;

      Self::top(&repository).context(error::Repository { path })
    })
    .await
    .context(error::RepositoryTask)?
  }

  pub(crate) async fn fast_forward(path: &Utf8Path) -> Result {
    Self::git(path, &["merge", "--ff-only", "--quiet", "@{upstream}"]).await?;

    Ok(())
  }

  pub(crate) async fn fetch(&self, name: &str) -> Result<Option<String>> {
    let Some((remote, branch)) = self.upstream(name).await? else {
      return Ok(None);
    };

    let tracking = format!("refs/remotes/{remote}/{branch}");

    let refspec = format!("+refs/heads/{branch}:{tracking}");

    let args = [
      "fetch",
      "--quiet",
      "--no-tags",
      "--no-recurse-submodules",
      "--no-write-fetch-head",
      "--",
      &remote,
      &refspec,
    ];

    let output = Self::command(&self.root, &args)
      .envs(Self::UNATTENDED)
      .output_shared()
      .await;

    command_output(&format!("git {}", args.join(" ")), output)?;

    self.resolve(&tracking).await.map(Some)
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

  pub(crate) async fn fork(&self) -> Result<String> {
    let trunk = match self.remote_head().await? {
      Some(head) => Some(head),
      None => self
        .trunk()
        .await?
        .map(|branch| format!("refs/heads/{branch}")),
    };

    if let Some(trunk) = trunk
      && let Ok(base) = Self::merge_base(&self.root, &trunk).await
    {
      return Ok(base);
    }

    Self::head(&self.root).await
  }

  async fn git(dir: &Utf8Path, args: &[&str]) -> Result<String> {
    let command = format!("git {}", args.join(" "));

    String::from_utf8(Self::output(dir, args).await?)
      .context(error::CommandUtf8 { command })
  }

  pub(crate) async fn head(path: &Utf8Path) -> Result<String> {
    Self::blocking(path, |repository| Ok(repository.head_id()?.to_string()))
      .await
  }

  pub(crate) async fn heads(
    path: &Utf8Path,
  ) -> Result<(Vec<String>, Vec<String>)> {
    let refs = Self::git(
      path,
      &[
        "for-each-ref",
        "--sort=-committerdate",
        "--format=%(refname:lstrip=2)%09%(worktreepath)",
        "refs/heads",
      ],
    )
    .await?;

    let here = Owned::resolve(path.as_std_path()).ok();

    let heads = refs
      .lines()
      .filter_map(|line| line.split_once('\t'))
      .collect::<Vec<(&str, &str)>>();

    let occupied = heads
      .iter()
      .filter(|(_, worktree)| {
        !worktree.is_empty() && Owned::resolve(Path::new(worktree)).ok() != here
      })
      .map(|(branch, _)| (*branch).to_owned())
      .collect();

    let branches = heads
      .into_iter()
      .map(|(branch, _)| branch.to_owned())
      .collect();

    Ok((branches, occupied))
  }

  async fn index(path: &Utf8Path) -> Result<PathBuf> {
    Self::blocking(path, |repository| Ok(repository.index_path())).await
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
    cache: &mut gix::diff::blob::Platform,
    location: &gix::bstr::BStr,
    old: Option<(gix::objs::tree::EntryMode, ObjectId)>,
    new: Option<(gix::objs::tree::EntryMode, ObjectId)>,
  ) -> Result<(u64, u64)> {
    let commit = |side: Option<(gix::objs::tree::EntryMode, ObjectId)>| {
      side.is_some_and(|(mode, _)| mode.is_commit())
    };

    if old.is_some() && new.is_some() && commit(old) != commit(new) {
      let (additions, _) = Self::lines(repository, cache, location, None, new)?;

      let (_, deletions) = Self::lines(repository, cache, location, old, None)?;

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
        .map_err(gix::Error::from)?;
    }

    let counts = gix::object::blob::diff::Platform {
      resource_cache: cache,
    }
    .line_counts()?;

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

    Self::open(&common).await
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

    let merged =
      Self::git(&self.root, &["merge-tree", "--write-tree", base, branch])
        .await
        .is_ok_and(|merged| merged.lines().next() == tree.lines().next());

    Ok(merged || self.squashed(base, branch).await?)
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
          path: String::from_utf8(path).context(error::CommandUtf8 {
            command: "git diff --numstat",
          })?,
        })
      })
      .collect()
  }

  async fn only(path: &Utf8Path, files: &[String]) -> Result<Vec<String>> {
    let pathspecs = Self::pathspecs(files);

    let names = [
      "diff",
      "--cached",
      "--name-only",
      "--no-renames",
      "-z",
      "--",
    ];

    let chosen = names
      .into_iter()
      .chain(pathspecs.iter().map(String::as_str))
      .collect::<Vec<&str>>();

    let chosen = Self::output(path, &chosen).await?;

    ensure! {
      !chosen.is_empty(),
      error::NothingToCommit { path },
    }

    if chosen == Self::output(path, &names).await? {
      return Ok(Vec::new());
    }

    Ok(
      ["--only".into(), "--".into()]
        .into_iter()
        .chain(pathspecs)
        .collect(),
    )
  }

  pub(crate) async fn open(path: &Utf8Path) -> Result<Self> {
    Self::blocking(path, Self::top).await
  }

  pub(crate) async fn operation(
    path: &Utf8Path,
  ) -> Result<Option<&'static str>> {
    Self::blocking(path, |repository| {
      Ok(repository.state().map(|state| match state {
        InProgress::ApplyMailbox | InProgress::ApplyMailboxRebase => "patch",
        InProgress::Bisect => "bisect",
        InProgress::CherryPick | InProgress::CherryPickSequence => {
          "cherry-pick"
        }
        InProgress::Merge => "merge",
        InProgress::Rebase | InProgress::RebaseInteractive => "rebase",
        InProgress::Revert | InProgress::RevertSequence => "revert",
      }))
    })
    .await
  }

  async fn output(dir: &Utf8Path, args: &[&str]) -> Result<Vec<u8>> {
    Self::output_with(dir, args, None).await
  }

  async fn output_with(
    dir: &Utf8Path,
    args: &[&str],
    index: Option<&Path>,
  ) -> Result<Vec<u8>> {
    let output = Self::command(dir, args)
      .envs(index.map(|index| ("GIT_INDEX_FILE", index)))
      .output_shared()
      .await;

    command_output(&format!("git {}", args.join(" ")), output)
  }

  async fn patch(
    dir: &Utf8Path,
    args: &[&str],
    index: Option<&Path>,
  ) -> Result<Option<String>> {
    let args = [&Self::DIFF[..], args].concat();

    let output = Self::output_with(dir, &args, index).await?;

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

  fn pathspecs(files: &[String]) -> Vec<String> {
    files
      .iter()
      .map(|file| format!(":(top,literal){file}"))
      .collect()
  }

  fn peel<'repository>(
    repository: &'repository gix::Repository,
    revision: &str,
  ) -> gix::Result<gix::Tree<'repository>> {
    repository
      .rev_parse_single(revision)
      .and_then(|id| id.object())
      .and_then(gix::Object::peel_to_tree)
  }

  pub(crate) async fn position(path: &Utf8Path) -> Result<Position> {
    Self::blocking(path, |repository| {
      Ok(Position {
        branch: repository
          .head_name()?
          .map(|name| name.shorten().to_string()),
        head: repository.head_id().ok().map(|id| id.to_string()),
        index: std::fs::metadata(repository.index_path())
          .and_then(|metadata| metadata.modified())
          .ok(),
      })
    })
    .await
  }

  pub(crate) async fn push(
    path: &Utf8Path,
    remote: &str,
    branch: Option<&str>,
    timeout: Duration,
  ) -> Result {
    let reference = branch
      .map_or_else(|| "HEAD".into(), |branch| format!("refs/heads/{branch}"));

    let tracked = match branch {
      Some(branch) => Self::git(
        path,
        &[
          "rev-parse",
          "--verify",
          "--end-of-options",
          &format!("{branch}@{{upstream}}"),
        ],
      )
      .await
      .is_ok(),
      None => false,
    };

    let args = if tracked {
      vec!["push", "--quiet", remote, &reference]
    } else {
      vec!["push", "--quiet", "--set-upstream", remote, &reference]
    };

    tokio::time::timeout(timeout, Self::git(path, &args))
      .await
      .ok()
      .context(error::Timeout {
        command: "git push",
        timeout,
      })??;

    Ok(())
  }

  pub(crate) async fn remote(&self) -> Result<Option<String>> {
    Self::blocking(&self.root, |repository| {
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

  async fn remote_head(&self) -> Result<Option<String>> {
    let Some(remote) = self.remote().await? else {
      return Ok(None);
    };

    let head = Self::git(
      &self.root,
      &[
        "symbolic-ref",
        "--quiet",
        &format!("refs/remotes/{remote}/HEAD"),
      ],
    )
    .await;

    Ok(head.ok().map(|head| head.trim().into()))
  }

  pub(crate) async fn remote_of(&self, branch: &str) -> Result<Option<String>> {
    let branch = branch.to_owned();

    let configured = Self::blocking(&self.root, move |repository| {
      Ok(
        repository
          .branch_remote_name(branch.as_str(), Direction::Push)
          .and_then(|name| name.as_symbol().map(str::to_owned)),
      )
    })
    .await?;

    match configured {
      Some(remote) => Ok(Some(remote)),
      None => self.remote().await,
    }
  }

  pub(crate) async fn remove_worktree(&self, owned: &Owned) -> Result {
    Self::git(
      &self.root,
      &["worktree", "remove", "--force", owned.path().as_str()],
    )
    .await?;

    Ok(())
  }

  pub(crate) async fn resolve(&self, base: &str) -> Result<String> {
    let revision = format!("{base}^{{commit}}");

    Self::blocking(&self.root, move |repository| {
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

  pub(crate) async fn restore(owned: &Owned, checkpoint: &str) -> Result {
    let path = owned.path();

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

    Self::blocking(path, move |repository| {
      let (tree, dirty) = Self::tree(repository)?;

      let changes = Self::count(
        repository,
        &Self::peel(repository, &base)?,
        &repository.find_tree(tree)?,
      )?;

      Ok(Snapshot {
        changes,
        dirty,
        tree: tree.to_string(),
      })
    })
    .await
  }

  async fn squashed(&self, base: &str, branch: &str) -> Result<bool> {
    let Ok(fork) = Self::git(&self.root, &["merge-base", base, branch]).await
    else {
      return Ok(false);
    };

    let branch = branch.to_owned();

    let squash = Self::blocking(&self.root, move |repository| {
      let signature = gix::actor::Signature {
        email: "mikage@localhost".into(),
        name: "mikage".into(),
        time: gix::date::Time::default(),
      };

      Ok(
        repository
          .write_object(gix::objs::Commit {
            author: signature.clone(),
            committer: signature,
            encoding: None,
            extra_headers: Vec::new(),
            message: "squash\n".into(),
            parents: std::iter::once(fork.trim().parse::<ObjectId>()?)
              .collect(),
            tree: Self::peel(repository, &branch)?.id,
          })?
          .to_string(),
      )
    })
    .await?;

    let cherry = Self::git(&self.root, &["cherry", base, &squash]).await?;

    Ok(cherry.starts_with('-'))
  }

  async fn stage(
    path: &Utf8Path,
    files: Option<&[String]>,
    index: Option<&Path>,
  ) -> Result {
    let Some(files) = files else {
      Self::output_with(path, &["add", "--all"], index).await?;

      return Ok(());
    };

    let (present, missing) = Self::pathspecs(files)
      .into_iter()
      .zip(files)
      .partition::<Vec<(String, &String)>, _>(|(_, file)| {
        path.join(file).symlink_metadata().is_ok()
      });

    for (command, files) in [
      (&["add", "--"][..], &present),
      (
        &["rm", "--cached", "--quiet", "--ignore-unmatch", "--"][..],
        &missing,
      ),
    ] {
      if files.is_empty() {
        continue;
      }

      let files = files
        .iter()
        .map(|(file, _)| file.as_str())
        .collect::<Vec<&str>>();

      Self::output_with(path, &[command, &files[..]].concat(), index).await?;
    }

    if missing.is_empty() {
      return Ok(());
    }

    let removed = [
      "diff",
      "--cached",
      "--name-only",
      "--no-renames",
      "-z",
      "--",
    ]
    .into_iter()
    .chain(missing.iter().map(|(file, _)| file.as_str()))
    .collect::<Vec<&str>>();

    let removed = Self::output_with(path, &removed, index).await?;

    let removed = removed.split(|byte| *byte == 0).collect::<Vec<&[u8]>>();

    if let Some((_, file)) = missing
      .iter()
      .find(|(_, file)| !removed.contains(&file.as_bytes()))
    {
      return error::FileGone { file: *file, path }.fail();
    }

    Ok(())
  }

  pub(crate) async fn staged(
    lease: &Lease,
    files: Option<&[String]>,
  ) -> Result<(String, Option<String>)> {
    let path = lease.path();

    let index = Self::index(path).await?;

    let scratch = index.with_extension("mikage");

    match tokio::fs::copy(&index, &scratch).await {
      Err(error) if error.kind() == io::ErrorKind::NotFound => {}
      result => {
        result.context(error::WorktreeFile { path: &index })?;
      }
    }

    let chosen = files.map_or_default(Self::pathspecs);

    let chosen = ["--"]
      .into_iter()
      .chain(chosen.iter().map(String::as_str))
      .collect::<Vec<&str>>();

    let staged = async {
      Self::stage(path, files, Some(&scratch)).await?;

      let stat = Self::output_with(
        path,
        &[&["diff", "--cached", "--stat"], &chosen[..]].concat(),
        Some(&scratch),
      )
      .await?;

      Ok((
        String::from_utf8(stat).context(error::CommandUtf8 {
          command: "git diff --cached --stat",
        })?,
        Self::patch(
          path,
          &[&["--cached"], &chosen[..]].concat(),
          Some(&scratch),
        )
        .await?,
      ))
    }
    .await;

    tokio::fs::remove_file(&scratch).await.ok();

    staged
  }

  fn status(
    repository: &gix::Repository,
    chosen: Vec<String>,
  ) -> gix::Result<Vec<gix::status::Item>> {
    repository
      .status(gix::progress::Discard)?
      .untracked_files(UntrackedFiles::Files)
      .tree_index_track_renames(TrackRenames::Disabled)
      .index_worktree_rewrites(None)
      .into_iter(chosen.into_iter().map(BString::from))?
      .collect::<gix::Result<Vec<gix::status::Item>>>()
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
    let root = path.to_owned();

    Self::blocking(path, move |repository| {
      let index = repository.index_or_empty()?;

      Ok(
        index
          .entries()
          .iter()
          .filter(|entry| entry.mode == gix::index::entry::Mode::COMMIT)
          .filter_map(|entry| str::from_utf8(entry.path(&index)).ok())
          .map(|submodule| root.join(submodule))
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
      Self::patch(path, &[base, "HEAD"], None).await?,
    ))
  }

  pub(crate) async fn switch(
    lease: &Lease,
    branch: &BranchName,
    create: bool,
  ) -> Result {
    let created = format!("--create={branch}");

    let branch = branch.to_string();

    let args = if create {
      vec!["switch", "--quiet", &created]
    } else {
      vec![
        "switch",
        "--quiet",
        "--no-guess",
        "--end-of-options",
        &branch,
      ]
    };

    match Self::git(lease.path(), &args).await {
      Err(Error::CommandStatus { stderr, .. })
        if stderr.starts_with(Self::OVERWRITTEN) =>
      {
        error::SwitchUncommitted.fail()
      }
      switched => switched.map(|_| ()),
    }
  }

  pub(crate) async fn taken(&self) -> Result<Vec<String>> {
    let refs = Self::git(
      &self.root,
      &[
        "for-each-ref",
        "--format=%(refname)",
        "refs/heads",
        "refs/remotes",
      ],
    )
    .await?;

    Ok(
      refs
        .lines()
        .filter_map(|name| {
          name.strip_prefix("refs/heads/").or_else(|| {
            let (_, branch) =
              name.strip_prefix("refs/remotes/")?.split_once('/')?;

            Some(branch)
          })
        })
        .map(str::to_owned)
        .collect(),
    )
  }

  fn top(repository: &gix::Repository) -> Result<Self> {
    let root = repository.workdir().context(error::RepositoryBare)?;

    let root = std::fs::canonicalize(root)
      .context(error::RepositoryRoot { path: root })?;

    Ok(Self {
      root: Utf8PathBuf::try_from(root).context(error::RootUtf8)?,
    })
  }

  pub(crate) async fn tracking(path: &Utf8Path) -> Result<Option<Upstream>> {
    let counts = match Self::git(
      path,
      &["rev-list", "--count", "--left-right", "HEAD...@{upstream}"],
    )
    .await
    {
      Ok(counts) => counts,
      Err(Error::CommandStatus { .. }) => return Ok(None),
      Err(error) => return Err(error),
    };

    Ok(
      counts
        .trim()
        .split_once('\t')
        .map(|(ahead, behind)| Upstream {
          ahead: ahead.parse().unwrap_or_default(),
          behind: behind.parse().unwrap_or_default(),
        }),
    )
  }

  fn tree(repository: &gix::Repository) -> Result<(ObjectId, bool)> {
    let items = Self::status(repository, Vec::new())?;

    let (mut pipeline, index) = repository.filter_pipeline(None)?;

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

    let mut editor =
      repository.edit_tree(repository.head_tree_id_or_empty()?)?;

    for (location, _) in entries.iter().filter(|(_, entry)| entry.is_none()) {
      editor.remove(location)?;
    }

    for (location, (kind, id)) in entries
      .iter()
      .filter_map(|(location, entry)| Some((location, (*entry)?)))
    {
      editor.upsert(location, kind, id)?;
    }

    Ok((editor.write()?.detach(), !items.is_empty()))
  }

  pub(crate) async fn trunk(&self) -> Result<Option<String>> {
    if let Some(head) = self.remote_head().await?
      && let Some(remote) = self.remote().await?
    {
      return Ok(
        head
          .strip_prefix(&format!("refs/remotes/{remote}/"))
          .map(str::to_owned),
      );
    }

    Self::blocking(&self.root, |repository| {
      let configured = repository
        .config_snapshot()
        .string("init.defaultBranch")
        .and_then(|branch| branch.to_str().ok().map(str::to_owned));

      for branch in configured
        .into_iter()
        .chain(["main", "master"].map(str::to_owned))
      {
        let reference = format!("refs/heads/{branch}");

        if repository.try_find_reference(reference.as_str())?.is_some() {
          return Ok(Some(branch));
        }
      }

      Ok(None)
    })
    .await
  }

  pub(crate) async fn unlock_worktree(&self, owned: &Owned) -> Result {
    Self::git(&self.root, &["worktree", "unlock", owned.path().as_str()])
      .await?;

    Ok(())
  }

  pub(crate) async fn upstream(
    &self,
    name: &str,
  ) -> Result<Option<(String, String)>> {
    let name = name.to_owned();

    Self::blocking(&self.root, move |repository| {
      let Some(reference) =
        repository.try_find_reference(name.as_str()).ok().flatten()
      else {
        return Ok(None);
      };

      let name = match reference.target() {
        TargetRef::Object(_) => reference.name().to_owned(),
        TargetRef::Symbolic(name) => name.to_owned(),
      };

      let remotes = repository
        .remote_names()
        .iter()
        .filter_map(|remote| remote.to_str().ok().map(str::to_owned))
        .collect::<BTreeSet<String>>();

      let Some((category, short)) = name.category_and_short_name() else {
        return Ok(None);
      };

      let Ok(short) = short.to_str() else {
        return Ok(None);
      };

      let target = match category {
        Category::LocalBranch => repository
          .branch_remote_name(short, Direction::Fetch)
          .and_then(|remote| remote.as_symbol().map(str::to_owned))
          .filter(|remote| remotes.contains(remote))
          .zip(
            repository
              .branch_remote_ref_name(name.as_ref(), Direction::Fetch)
              .and_then(Result::ok),
          )
          .and_then(|(remote, merge)| {
            let (category, branch) = merge.category_and_short_name()?;

            (category == Category::LocalBranch)
              .then_some((remote, branch.to_str().ok()?.to_owned()))
          })
          .or_else(|| Some(("origin".into(), short.into()))),
        Category::RemoteBranch => remotes.iter().rev().find_map(|remote| {
          let branch =
            short.strip_prefix(remote.as_str())?.strip_prefix('/')?;

          Some((remote.clone(), branch.to_owned()))
        }),
        _ => None,
      };

      Ok(target.filter(|(remote, branch)| {
        remotes.contains(remote) && branch != "HEAD"
      }))
    })
    .await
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

  async fn write_index(index: PathBuf, content: Vec<u8>) -> io::Result<()> {
    tokio::task::spawn_blocking(move || {
      let lock = index.with_extension("lock");

      let mut file = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&lock)?;

      let written = file
        .write_all(&content)
        .and_then(|()| std::fs::rename(&lock, index));

      if written.is_err() {
        std::fs::remove_file(lock)?;
      }

      written
    })
    .await?
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    indoc::{formatdoc, indoc},
    tempfile::TempDir,
  };

  fn owned(path: &Utf8Path) -> Owned {
    Owned::new(path.parent().unwrap(), path, []).unwrap()
  }

  fn repository() -> (TempDir, Checkout) {
    let dir = TempDir::new().unwrap();

    let path =
      Utf8PathBuf::try_from(dir.path().canonicalize().unwrap()).unwrap();

    (dir, Checkout::create(&path))
  }

  #[tokio::test]
  async fn checkpoint() {
    let (_dir, checkout) = repository();

    checkout
      .write(".gitignore", "qux\n")
      .write("foo", "a\n")
      .write("corge", "g\n")
      .commit("foo")
      .write("foo", "b\n")
      .write("bar/grault", "c\n");

    std::fs::remove_file(checkout.path().join("corge")).unwrap();

    let checkpoint = Repository::checkpoint(
      checkout.path(),
      "refs/mikage/checkpoints/foo/bar",
    )
    .await
    .unwrap();

    assert_eq!(
      checkout.git(&["rev-parse", "refs/mikage/checkpoints/foo/bar"]),
      checkpoint,
    );

    assert_eq!(
      checkout.git(&["ls-tree", "-r", "--name-only", &checkpoint]),
      ".gitignore\nbar/grault\nfoo",
    );

    assert_eq!(
      checkout.git(&["status", "--porcelain"]),
      " D corge\n M foo\n?? bar/",
    );

    checkout.write("foo", "d\n");

    checkout.git(&["commit", "--quiet", "--all", "--message", "bar"]);

    let head = checkout.git(&["rev-parse", "HEAD"]);

    std::fs::remove_dir_all(checkout.path().join("bar")).unwrap();

    checkout.write("baz", "e\n").write("qux", "f\n");

    Repository::restore(&owned(checkout.path()), &checkpoint)
      .await
      .unwrap();

    assert_eq!(
      std::fs::read_to_string(checkout.path().join("foo")).unwrap(),
      "b\n",
    );

    assert_eq!(
      std::fs::read_to_string(checkout.path().join("bar/grault")).unwrap(),
      "c\n",
    );

    assert!(!checkout.path().join("baz").exists());

    assert!(checkout.path().join("qux").exists());

    assert_eq!(checkout.git(&["rev-parse", "HEAD"]), head);

    assert_eq!(checkout.git(&["status", "--porcelain"]), " M foo\n?? bar/");

    Repository::discover(checkout.path())
      .await
      .unwrap()
      .delete_refs("refs/mikage/checkpoints/foo")
      .await
      .unwrap();

    assert_eq!(checkout.git(&["for-each-ref", "refs/mikage"]), "");
  }

  #[tokio::test]
  async fn clear_worktree() {
    async fn case(damage: impl FnOnce(&Utf8Path, &Utf8Path)) {
      let (_dir, checkout) = repository();

      let (foo, bar) =
        (checkout.path().join("foo"), checkout.path().join("bar"));

      for worktree in [&foo, &bar] {
        checkout.git(&[
          "worktree",
          "add",
          "--no-checkout",
          "--lock",
          "--reason=initializing",
          worktree.as_str(),
        ]);
      }

      let admin = checkout.path().join(".git/worktrees/foo");

      std::fs::write(admin.join("commondir"), "").unwrap();

      damage(&admin, &foo);

      Repository::open(checkout.path())
        .await
        .unwrap()
        .clear_worktree(&owned(&foo))
        .await
        .unwrap();

      assert!(!foo.exists());

      assert_eq!(
        checkout.git(&["worktree", "list", "--porcelain"]),
        formatdoc! {"
          worktree {root}
          HEAD {head}
          branch refs/heads/{branch}

          worktree {bar}
          HEAD {head}
          branch refs/heads/bar
          locked initializing",
          branch = checkout.git(&["branch", "--show-current"]),
          head = checkout.git(&["rev-parse", "HEAD"]),
          root = checkout.path(),
        },
      );
    }

    case(|_, worktree| std::fs::write(worktree.join(".git"), "").unwrap())
      .await;

    case(|admin, worktree| {
      std::fs::remove_file(admin.join("locked")).unwrap();
      std::fs::remove_dir_all(worktree).unwrap();
    })
    .await;
  }

  #[tokio::test]
  async fn files() {
    let (_dir, checkout) = repository();

    checkout
      .write(".gitignore", "baz\n")
      .write("foo", "")
      .write("baz", "")
      .write("bar/qux", "");

    checkout.git(&["add", "foo"]);

    assert_eq!(
      Repository::discover(checkout.path())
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
    let (_dir, checkout) = repository();

    let subdirectory = checkout.path().join("foo");

    std::fs::create_dir(&subdirectory).unwrap();

    assert_eq!(
      Repository::discover(&subdirectory).await.unwrap().root(),
      checkout.path(),
    );
  }

  #[tokio::test]
  async fn open() {
    let (_dir, checkout) = repository();

    let subdirectory = checkout.path().join("foo");

    checkout.write("foo/bar", "");

    assert_eq!(
      ErrorChain(&Repository::open(&subdirectory).await.unwrap_err())
        .to_string(),
      format!(
        "failed to open git repository: \"{subdirectory}\" does not appear to \
         be a git repository: Missing HEAD at \".git/HEAD\"",
      ),
    );

    assert_eq!(
      Repository::git(&subdirectory, &["add", "--all"])
        .await
        .unwrap_err()
        .to_string(),
      "`git add --all` failed: fatal: not a git repository (or any of the \
       parent directories): .git",
    );
  }

  #[tokio::test]
  async fn staged() {
    let (_dir, checkout) = repository();

    checkout.write("foo", "a\n").git(&["add", "foo"]);

    checkout.write("foo", "b\n").write("bar", "c\n");

    let index = std::fs::read(checkout.path().join(".git/index")).unwrap();

    let lease = Lease::new(&Arc::default(), checkout.path()).unwrap();

    let (stat, _) = Repository::staged(&lease, None).await.unwrap();

    assert_eq!(
      stat,
      " bar | 1 +\n foo | 1 +\n 2 files changed, 2 insertions(+)\n",
    );

    assert_eq!(
      std::fs::read(checkout.path().join(".git/index")).unwrap(),
      index,
    );

    assert!(!checkout.path().join(".git/index.mikage").exists());
  }

  #[tokio::test]
  async fn write_index() {
    let (_dir, checkout) = repository();

    let index = checkout.path().join(".git/index");

    let lock = checkout.path().join(".git/index.lock");

    std::fs::write(&lock, "foo").unwrap();

    Repository::write_index(index.clone().into(), Vec::new())
      .await
      .unwrap_err();

    assert_eq!(checkout.read(".git/index.lock"), "foo");

    std::fs::remove_file(&lock).unwrap();

    std::fs::remove_file(&index).unwrap();

    std::fs::create_dir_all(index.join("foo")).unwrap();

    Repository::write_index(index.clone().into(), Vec::new())
      .await
      .unwrap_err();

    assert!(!lock.exists());
  }

  #[tokio::test]
  async fn trunk() {
    let (_dir, checkout) = repository();

    let repository = Repository::open(checkout.path()).await.unwrap();

    checkout.git(&["config", "init.defaultBranch", "foo"]);

    for (args, expected) in [
      (&["branch", "-M", "qux"][..], None),
      (&["branch", "master"], Some("master")),
      (&["branch", "main"], Some("main")),
      (&["branch", "foo"], Some("foo")),
      (&["remote", "add", "bar/baz", "/corge"], Some("foo")),
      (
        &[
          "symbolic-ref",
          "refs/remotes/bar/baz/HEAD",
          "refs/remotes/bar/baz/qux",
        ],
        Some("qux"),
      ),
    ] {
      checkout.git(args);
      assert_eq!(repository.trunk().await.unwrap().as_deref(), expected);
    }
  }

  #[tokio::test]
  async fn discover_error() {
    let dir = TempDir::new().unwrap();

    let path =
      Utf8PathBuf::try_from(dir.path().canonicalize().unwrap()).unwrap();

    assert_eq!(
      ErrorChain(&Repository::discover(&path).await.unwrap_err()).to_string(),
      format!(
        "failed to open git repository: Could not find a git repository in \"{path}\" or in any of its parents",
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

    let mut budget = Repository::DIFF_BYTES;

    assert_eq!(
      Repository::cap(b"foo\n@@\nbar\nb\xffz\nqux\n", &mut budget),
      ("foo\n@@\nbar\n".into(), true),
    );
  }

  #[tokio::test]
  async fn commit_files() {
    let (_dir, checkout) = repository();

    checkout
      .write("foo", "a\n")
      .write("bar", "b\n")
      .write("baz", "c\n")
      .write("qux", "d\n")
      .commit("foo");

    checkout.git(&["mv", "foo", "f*o"]);

    checkout
      .write("bar", "e\n")
      .write("baz", "f\n")
      .write("fxo", "g\n")
      .write("new", "h\n");

    checkout.git(&["add", "baz"]);

    std::fs::remove_file(checkout.path().join("qux")).unwrap();

    let lease = Lease::new(&Arc::default(), checkout.path()).unwrap();

    let files = ["foo", "f*o", "new", "qux"].map(String::from);

    assert_eq!(
      Repository::staged(&lease, Some(&files)).await.unwrap().0,
      " foo => f*o | 0\n new        | 1 +\n qux        | 1 -\n 3 files changed, 1 \
       insertion(+), 1 deletion(-)\n",
    );

    Repository::commit(&lease, "bar", Some(&files))
      .await
      .unwrap();

    assert_eq!(
      checkout.git(&["show", "--format=%s", "--name-status", "--no-renames"]),
      "bar\n\nA\tf*o\nD\tfoo\nA\tnew\nD\tqux",
    );

    let status = " M bar\nM  baz\n?? fxo";

    assert_eq!(checkout.git(&["status", "--porcelain"]), status);

    for (files, message) in [
      (&["new"][..], "no changes to commit in"),
      (&["bar", "bob"][..], "no file `bob` to commit in"),
    ] {
      let files = files
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<String>>();

      assert_eq!(
        Repository::commit(&lease, "baz", Some(&files))
          .await
          .unwrap_err()
          .to_string(),
        format!("{message} `{}`", checkout.path()),
      );

      assert_eq!(checkout.git(&["status", "--porcelain"]), status);
    }
  }

  #[tokio::test]
  async fn commit_hook() {
    let (_dir, checkout) = repository();

    let hook = checkout.path().join(".git/hooks/post-commit");

    let mut gate = Gate::new(&checkout.path().join(".git/foo"));

    std::fs::write(&hook, "#!/bin/sh\nread line < .git/foo &").unwrap();

    std::fs::set_permissions(&hook, PermissionsExt::from_mode(0o755)).unwrap();

    checkout.write("bar", "baz");

    Repository::commit(
      &Lease::new(&Arc::default(), checkout.path()).unwrap(),
      "qux",
      None,
    )
    .await
    .unwrap();

    gate.open();

    assert_eq!(checkout.git(&["log", "-1", "--format=%s"]), "qux");
  }

  #[tokio::test]
  async fn diff() {
    let (_dir, checkout) = repository();

    checkout.write("foo", "a\nb\n").commit("bar");

    let base = checkout.git(&["rev-parse", "HEAD"]);

    checkout.write("foo", "a\nc\n").write("bar", "baz\n");

    let snapshot = Repository::snapshot(checkout.path(), &base).await.unwrap();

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

    let files =
      Repository::compare(checkout.path(), &base, &snapshot.tree, false)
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

    assert_eq!(checkout.git(&["diff", "--cached", "--name-only"]), "");

    std::fs::remove_file(checkout.path().join("foo")).unwrap();

    std::os::unix::fs::symlink("bar", checkout.path().join("foo")).unwrap();

    checkout.write("qux", "baz\n");

    let snapshot = Repository::snapshot(checkout.path(), &base).await.unwrap();

    let files =
      Repository::compare(checkout.path(), &base, &snapshot.tree, false)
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
    let (_dir, checkout) = repository();

    checkout.git(&["config", "diff.submodule", "log"]);

    let head = checkout.git(&["rev-parse", "HEAD"]);

    let submodule = format!("160000,{head},bar");

    checkout.git(&["update-index", "--add", "--cacheinfo", &submodule]);

    checkout.write("foo", "bar\n");

    checkout.git(&["add", "foo"]);

    let tree = checkout.git(&["write-tree"]);

    let files = Repository::compare(checkout.path(), &head, &tree, false)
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
    let (_dir, checkout) = repository();

    let foo = checkout.path().join("foo");

    std::fs::write(&foo, "bar").unwrap();

    checkout.git(&["add", "foo"]);

    std::fs::remove_file(&foo).unwrap();

    std::fs::write(&foo, "bar").unwrap();

    let index = std::fs::read(checkout.path().join(".git/index")).unwrap();

    assert!(Repository::dirty(checkout.path(), None).await.unwrap());

    assert_eq!(
      std::fs::read(checkout.path().join(".git/index")).unwrap(),
      index,
    );
  }

  #[tokio::test]
  async fn linked() {
    let (_dir, checkout) = repository();

    let (_other, other) = repository();

    checkout.git(&[
      "-c",
      "protocol.file.allow=always",
      "submodule",
      "--quiet",
      "add",
      other.path().as_str(),
      "foo",
    ]);

    let repository = Repository::open(&checkout.path().join("foo"))
      .await
      .unwrap();

    let path = checkout.path().join("bar");

    repository
      .add_worktree(&owned(&path), "baz", None)
      .await
      .unwrap();

    assert_eq!(Repository::linked(&path).await.unwrap(), repository);
  }

  #[tokio::test]
  async fn stranded() {
    let (_dir, checkout) = repository();

    let (_other, other) = repository();

    let stranded = || async {
      assert!(!Repository::dirty(checkout.path(), None).await.unwrap());
      Repository::stranded(checkout.path()).await.unwrap()
    };

    let commit = || checkout.commit("foo");

    commit();

    assert_eq!(stranded().await, None);

    checkout.git(&["switch", "-q", "--detach"]);

    assert_eq!(stranded().await, None);

    commit();

    assert_eq!(stranded().await, Some("commits on no branch"));

    checkout.git(&["switch", "-qc", "foo"]);

    checkout.git(&[
      "-c",
      "protocol.file.allow=always",
      "submodule",
      "--quiet",
      "add",
      other.path().as_str(),
      "bar",
    ]);

    commit();

    assert_eq!(stranded().await, None);

    Checkout::new(&checkout.path().join("bar")).commit("foo");

    commit();

    assert_eq!(stranded().await, Some("unpushed submodule commits"));
  }

  #[tokio::test]
  async fn worktree() {
    let (_dir, checkout) = repository();

    let repository = Repository::discover(checkout.path()).await.unwrap();

    let owned = owned(&checkout.path().join("foo"));

    let path = owned.path();

    repository.add_worktree(&owned, "bar", None).await.unwrap();

    assert_eq!(
      checkout.git(&["-C", "foo", "branch", "--show-current"]),
      "bar",
    );

    repository.unlock_worktree(&owned).await.unwrap();

    repository.remove_worktree(&owned).await.unwrap();

    assert!(!path.exists());

    repository.add_worktree(&owned, "bar", None).await.unwrap();

    repository.clear_worktree(&owned).await.unwrap();

    assert!(!path.exists());

    repository.add_worktree(&owned, "bar", None).await.unwrap();

    std::fs::remove_dir_all(path).unwrap();

    repository.clear_worktree(&owned).await.unwrap();

    repository.add_worktree(&owned, "bar", None).await.unwrap();

    repository.unlock_worktree(&owned).await.unwrap();

    checkout.git(&["worktree", "lock", "foo"]);

    repository.clear_worktree(&owned).await.unwrap();

    assert!(path.exists());

    assert_eq!(
      checkout.git(&["-C", "foo", "branch", "--show-current"]),
      "bar",
    );
  }
}
