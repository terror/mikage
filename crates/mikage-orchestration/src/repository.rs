use {super::*, tokio::process::Command};

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Repository {
  root: Utf8PathBuf,
}

impl Repository {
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

  pub(crate) async fn discover(path: &Utf8Path) -> Result<Self> {
    let root = Self::git(path, &["rev-parse", "--show-toplevel"]).await?;

    Ok(Self {
      root: root.trim_end().into(),
    })
  }

  async fn git(dir: &Utf8Path, args: &[&str]) -> Result<String> {
    let command = args.join(" ");

    let output = Command::new("git")
      .arg("-C")
      .arg(dir)
      .args(args)
      .output()
      .await
      .context(error::GitInvoke { command: &command })?;

    let utf8 = |bytes| {
      String::from_utf8(bytes).context(error::GitUtf8 { command: &command })
    };

    ensure! {
      output.status.success(),
      error::GitStatus {
        command: &command,
        stderr: utf8(output.stderr)?.trim_end(),
      },
    }

    utf8(output.stdout)
  }

  pub(crate) async fn head(path: &Utf8Path) -> Result<String> {
    Ok(
      Self::git(path, &["rev-parse", "HEAD"])
        .await?
        .trim_end()
        .into(),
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

  pub(crate) fn root(&self) -> &Utf8Path {
    &self.root
  }
}

#[cfg(test)]
mod tests {
  use {super::*, std::process, tempfile::TempDir};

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
