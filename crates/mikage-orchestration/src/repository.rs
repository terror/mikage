use {super::*, tokio::process::Command};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Repository {
  root: Utf8PathBuf,
}

impl Repository {
  const DIFF: [&str; 4] =
    ["diff", "--no-renames", "--no-color", "--no-ext-diff"];

  pub(crate) async fn add_worktree(
    &self,
    path: &Utf8Path,
    branch: &str,
    base: Option<&str>,
  ) -> Result<Worktree> {
    let mut args = vec!["worktree", "add", "-b", branch, path.as_str()];

    args.extend(base);

    Self::git(&self.root, &args).await?;

    Ok(Worktree {
      branch: branch.into(),
      path: path.into(),
    })
  }

  pub(crate) async fn branch(path: &Utf8Path) -> Result<Option<String>> {
    let branch = Self::git(path, &["branch", "--show-current"]).await?;

    Ok(Some(branch.trim_end().to_owned()).filter(|branch| !branch.is_empty()))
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

    let current = Self::git(&self.root, &["branch", "--show-current"]).await?;

    let current =
      Some(current.trim_end().to_owned()).filter(|current| !current.is_empty());

    Ok((branches, current))
  }

  pub(crate) async fn changes(
    path: &Utf8Path,
    from: &str,
    to: &str,
  ) -> Result<Vec<FileChange>> {
    Self::numstat(path, &[from, to], false, None).await
  }

  pub(crate) async fn checkpoint(
    path: &Utf8Path,
    reference: &str,
  ) -> Result<String> {
    let scratch = Self::scratch(path).await?;

    let tree = Self::tree(path, &scratch).await;

    tokio::fs::remove_file(&scratch).await.ok();

    let commit = Self::git(
      path,
      &[
        "-c",
        "user.name=mikage",
        "-c",
        "user.email=mikage@localhost",
        "-c",
        "commit.gpgsign=false",
        "commit-tree",
        &tree?,
        "-p",
        "HEAD",
        "-m",
        reference,
      ],
    )
    .await?;

    let commit = commit.trim_end();

    Self::git(path, &["update-ref", reference, commit]).await?;

    Ok(commit.into())
  }

  pub(crate) async fn commit(path: &Utf8Path, message: &str) -> Result<String> {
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
    Self::patches(path, &[from, to], ignore_whitespace, None).await
  }

  pub(crate) async fn delete_refs(&self, prefix: &str) -> Result {
    let references =
      Self::git(&self.root, &["for-each-ref", "--format=%(refname)", prefix])
        .await?;

    for reference in references.lines() {
      Self::git(&self.root, &["update-ref", "-d", reference]).await?;
    }

    Ok(())
  }

  pub(crate) async fn diff(
    path: &Utf8Path,
    base: &str,
    ignore_whitespace: bool,
  ) -> Result<Vec<FileDiff>> {
    let scratch = Self::scratch(path).await?;

    let result =
      Self::scratch_diff(path, base, ignore_whitespace, &scratch).await;

    tokio::fs::remove_file(&scratch).await.ok();

    result
  }

  pub(crate) async fn dirty(path: &Utf8Path) -> Result<bool> {
    Ok(
      !Self::output(
        path,
        &["--no-optional-locks", "status", "--porcelain", "-z"],
        None,
      )
      .await?
      .is_empty(),
    )
  }

  pub(crate) async fn discover(path: &Utf8Path) -> Result<Self> {
    let root = Self::git(path, &["rev-parse", "--show-toplevel"]).await?;

    Ok(Self {
      root: root.trim_end().into(),
    })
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
      None,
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

    String::from_utf8(Self::output(dir, args, None).await?)
      .context(error::GitUtf8 { command: &command })
  }

  pub(crate) async fn head(path: &Utf8Path) -> Result<String> {
    Ok(
      Self::git(path, &["rev-parse", "HEAD"])
        .await?
        .trim_end()
        .into(),
    )
  }

  pub(crate) async fn init(root: &Utf8Path) -> Result<Self> {
    if Self::git(root, &["rev-parse", "--verify", "HEAD"])
      .await
      .is_err()
    {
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

    Self::discover(root).await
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

  async fn numstat(
    worktree: &Utf8Path,
    revisions: &[&str],
    ignore_whitespace: bool,
    index: Option<&Utf8Path>,
  ) -> Result<Vec<FileChange>> {
    let numstat = [
      Self::DIFF.as_slice(),
      Self::whitespace(ignore_whitespace),
      &["--numstat", "-z"],
      revisions,
    ]
    .concat();

    let numstat = Self::output(worktree, &numstat, index).await?;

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

  async fn output(
    dir: &Utf8Path,
    args: &[&str],
    index: Option<&Utf8Path>,
  ) -> Result<Vec<u8>> {
    let command = args.join(" ");

    let mut git = Command::new("git");

    git
      .arg("-C")
      .arg(dir)
      .args(args)
      .env("GIT_TERMINAL_PROMPT", "0");

    if let Some(index) = index {
      git.env("GIT_INDEX_FILE", index);
    }

    let output = git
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

  async fn patches(
    worktree: &Utf8Path,
    revisions: &[&str],
    ignore_whitespace: bool,
    index: Option<&Utf8Path>,
  ) -> Result<Vec<FileDiff>> {
    let changes =
      Self::numstat(worktree, revisions, ignore_whitespace, index).await?;

    let unified = [
      Self::DIFF.as_slice(),
      Self::whitespace(ignore_whitespace),
      revisions,
    ]
    .concat();

    let unified = Self::output(worktree, &unified, index).await?;

    let mut chunks = Vec::<Vec<u8>>::new();

    for line in unified.split_inclusive(|byte| *byte == b'\n') {
      match chunks.last_mut() {
        Some(chunk) if !line.starts_with(b"diff --git ") => {
          chunk.extend_from_slice(line);
        }
        _ => chunks.push(line.to_vec()),
      }
    }

    Ok(
      changes
        .into_iter()
        .zip(chunks.into_iter().map(Some).chain(std::iter::repeat(None)))
        .map(|(change, chunk)| FileDiff {
          additions: change.additions,
          deletions: change.deletions,
          patch: chunk
            .and_then(|chunk| String::from_utf8(chunk).ok())
            .unwrap_or_default(),
          path: change.path,
        })
        .collect(),
    )
  }

  pub(crate) async fn push(path: &Utf8Path, remote: &str) -> Result {
    Self::git(path, &["push", "--quiet", "--set-upstream", remote, "HEAD"])
      .await?;

    Ok(())
  }

  pub(crate) async fn remote(&self) -> Result<Option<String>> {
    let remotes = Self::git(&self.root, &["remote"]).await?;

    let remotes = remotes.lines().collect::<Vec<&str>>();

    Ok(
      remotes
        .iter()
        .find(|remote| **remote == "origin")
        .or(remotes.first())
        .map(|remote| (*remote).to_owned()),
    )
  }

  pub(crate) async fn remove_worktree(&self, path: &Utf8Path) -> Result {
    Self::git(
      &self.root,
      &["worktree", "remove", "--force", path.as_str()],
    )
    .await?;

    Ok(())
  }

  pub(crate) async fn resolve(&self, base: &str) -> Result<String> {
    let revision = format!("{base}^{{commit}}");

    Self::git(
      &self.root,
      &[
        "rev-parse",
        "--verify",
        "--quiet",
        "--end-of-options",
        &revision,
      ],
    )
    .await
    .ok()
    .map(|commit| commit.trim_end().to_owned())
    .context(error::BaseNotFound { base })
  }

  pub(crate) async fn restore(path: &Utf8Path, checkpoint: &str) -> Result {
    Self::git(path, &["read-tree", "--reset", "-u", checkpoint]).await?;

    Self::git(path, &["clean", "--force", "-d", "--quiet"]).await?;

    Self::git(path, &["reset", "--quiet"]).await?;

    Ok(())
  }

  pub(crate) fn root(&self) -> &Utf8Path {
    &self.root
  }

  async fn scratch(path: &Utf8Path) -> Result<Utf8PathBuf> {
    static SCRATCH: AtomicU64 = AtomicU64::new(0);

    let index = Self::git(path, &["rev-parse", "--git-path", "index"]).await?;

    let index = path.join(index.trim_end());

    let scratch = index.with_extension(format!(
      "mikage-{}-{}",
      process::id(),
      SCRATCH.fetch_add(1, Ordering::Relaxed),
    ));

    if index.exists() {
      tokio::fs::copy(&index, &scratch)
        .await
        .context(error::DiffIndex { path: &scratch })?;
    }

    Ok(scratch)
  }

  async fn scratch_diff(
    worktree: &Utf8Path,
    base: &str,
    ignore_whitespace: bool,
    index: &Utf8Path,
  ) -> Result<Vec<FileDiff>> {
    Self::output(worktree, &["add", "-A"], Some(index)).await?;

    Self::patches(
      worktree,
      &["--cached", base],
      ignore_whitespace,
      Some(index),
    )
    .await
  }

  async fn tree(path: &Utf8Path, index: &Utf8Path) -> Result<String> {
    Self::output(path, &["add", "-A"], Some(index)).await?;

    let tree = Self::output(path, &["write-tree"], Some(index)).await?;

    Ok(
      String::from_utf8(tree)
        .context(error::GitUtf8 {
          command: "write-tree",
        })?
        .trim_end()
        .into(),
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

    fixture.git(&["add", "."]);

    commit("foo");

    std::fs::write(fixture.path.join("foo"), "b\n").unwrap();

    std::fs::write(fixture.path.join("bar"), "c\n").unwrap();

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
      ".gitignore\nbar\nfoo\n",
    );

    assert_eq!(fixture.git(&["status", "--porcelain"]), " M foo\n?? bar\n");

    std::fs::write(fixture.path.join("foo"), "d\n").unwrap();

    commit("bar");

    let head = fixture.git(&["rev-parse", "HEAD"]);

    std::fs::remove_file(fixture.path.join("bar")).unwrap();

    std::fs::write(fixture.path.join("baz"), "e\n").unwrap();

    std::fs::write(fixture.path.join("qux"), "f\n").unwrap();

    Repository::restore(&fixture.path, &checkpoint)
      .await
      .unwrap();

    assert_eq!(
      std::fs::read_to_string(fixture.path.join("foo")).unwrap(),
      "b\n",
    );

    assert_eq!(
      std::fs::read_to_string(fixture.path.join("bar")).unwrap(),
      "c\n",
    );

    assert!(!fixture.path.join("baz").exists());

    assert!(fixture.path.join("qux").exists());

    assert_eq!(fixture.git(&["rev-parse", "HEAD"]), head);

    assert_eq!(fixture.git(&["status", "--porcelain"]), " M foo\n?? bar\n");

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
  async fn discover_error() {
    let fixture = Fixture::new();

    assert_eq!(
      Repository::discover(&fixture.path)
        .await
        .unwrap_err()
        .to_string(),
      "`git rev-parse --show-toplevel` failed: fatal: not a git repository (or any of the parent directories): .git",
    );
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

    let files = Repository::diff(&fixture.path, base.trim_end(), false)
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
        },
      ],
    );

    assert_eq!(fixture.git(&["diff", "--cached", "--name-only"]), "");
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

    repository.remove_worktree(&path).await.unwrap();

    assert!(!path.exists());
  }
}
