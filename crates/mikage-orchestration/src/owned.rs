use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct Owned(Utf8PathBuf);

impl Owned {
  pub(crate) fn new<'a>(
    worktrees: &Utf8Path,
    path: &Utf8Path,
    roots: impl IntoIterator<Item = &'a Utf8Path>,
  ) -> Option<Self> {
    let target = Self::resolve(path.as_std_path()).ok()?;

    let worktrees = Self::resolve(worktrees.as_std_path()).ok()?;

    if target.parent() != Some(&worktrees) {
      return None;
    }

    roots
      .into_iter()
      .map(|root| {
        Self::resolve(root.as_std_path()).unwrap_or_else(|_| root.into())
      })
      .all(|root| !root.starts_with(&target))
      .then(|| Self(path.into()))
  }

  pub(crate) fn path(&self) -> &Utf8Path {
    &self.0
  }

  pub(crate) fn resolve(path: &Path) -> io::Result<PathBuf> {
    match std::fs::canonicalize(path) {
      Err(error) if error.kind() == io::ErrorKind::NotFound => {
        match (path.parent(), path.file_name()) {
          (Some(parent), Some(name)) => Ok(Self::resolve(parent)?.join(name)),
          _ => Err(error),
        }
      }
      result => result,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, tempfile::TempDir};

  #[test]
  fn new() {
    let dir = TempDir::new().unwrap();

    let dir =
      Utf8PathBuf::try_from(dir.path().canonicalize().unwrap()).unwrap();

    std::fs::create_dir_all(dir.join("worktrees/foo/bar")).unwrap();

    std::fs::create_dir(dir.join("baz")).unwrap();

    for (target, link) in [("baz", "worktrees/link"), ("worktrees", "link")] {
      std::os::unix::fs::symlink(dir.join(target), dir.join(link)).unwrap();
    }

    let case = |path: &str, root: &str, owned: bool| {
      let (path, root) = (dir.join(path), dir.join(root));

      assert_eq!(
        Owned::new(&dir.join("worktrees"), &path, [root.as_path()]),
        owned.then(|| Owned(path.clone())),
        "{path} with a project at {root}",
      );
    };

    case("worktrees/foo", "baz", true);
    case("worktrees/qux", "baz", true);
    case("link/foo", "baz", true);
    case("worktrees/foo", "", true);
    case("worktrees/foo", "worktrees/foobar", true);
    case("worktrees", "baz", false);
    case("worktrees/foo/bar", "baz", false);
    case("worktrees/foo/../../baz", "foo", false);
    case("worktrees/link", "foo", false);
    case("baz", "foo", false);
    case("worktrees/foo", "worktrees/foo", false);
    case("worktrees/foo", "worktrees/foo/bar", false);
    case("worktrees/foo", "link/foo", false);
    case("worktrees/foo", "baz/../worktrees/foo", false);
    case("worktrees/foo", "worktrees/FOO", !cfg!(target_os = "macos"));
  }
}
