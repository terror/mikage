use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct WorktreePath(Utf8PathBuf);

impl WorktreePath {
  const LIMIT: u64 = 1 << 20;

  fn load(&self, worktree: &Utf8Path) -> Result<(FileContents, u64)> {
    let path = worktree.join(&self.0);

    let read = error::WorktreeFile { path: &path };

    let root = worktree.canonicalize_utf8().context(read)?;

    let file = path.canonicalize_utf8().context(read)?;

    ensure!(
      file.starts_with(&root),
      error::WorktreePathOutside { path: &self.0 },
    );

    let metadata = std::fs::metadata(&file).context(read)?;

    ensure!(
      metadata.is_file(),
      error::WorktreePathSpecial { path: &self.0 },
    );

    let mut bytes = Vec::new();

    std::fs::File::open(&file)
      .and_then(|file| file.take(Self::LIMIT).read_to_end(&mut bytes))
      .context(read)?;

    let size = metadata.len();

    let truncated = size > Self::LIMIT;

    let text = match String::from_utf8(bytes) {
      Ok(text) => Some(text),
      Err(error) if truncated && error.utf8_error().error_len().is_none() => {
        let valid = error.utf8_error().valid_up_to();

        let mut bytes = error.into_bytes();

        bytes.truncate(valid);

        String::from_utf8(bytes).ok()
      }
      Err(_) => None,
    };

    let contents = match text.filter(|text| !text.contains('\0')) {
      Some(text) => FileContents::Text { text, truncated },
      None => FileContents::Binary,
    };

    Ok((contents, size))
  }

  pub(crate) async fn read(
    self,
    worktree: Utf8PathBuf,
  ) -> Result<(FileContents, u64)> {
    let path = worktree.join(&self.0);

    tokio::task::spawn_blocking(move || self.load(&worktree))
      .await
      .map_err(io::Error::from)
      .context(error::WorktreeFile { path })?
  }
}

impl FromStr for WorktreePath {
  type Err = Error;

  fn from_str(s: &str) -> Result<Self> {
    let path = Utf8PathBuf::from(s);

    ensure! {
      !s.is_empty()
        && path
          .components()
          .all(|component| matches!(component, Utf8Component::Normal(_))),
      error::WorktreePathOutside { path },
    }

    Ok(Self(path))
  }
}

#[cfg(test)]
mod tests {
  use {super::*, tempfile::TempDir};

  #[test]
  fn load() {
    #[track_caller]
    fn case(
      worktree: &Utf8Path,
      path: &str,
      expected: Result<(FileContents, u64), &str>,
    ) {
      assert_eq!(
        path
          .parse::<WorktreePath>()
          .and_then(|path| path.load(worktree))
          .map_err(|error| error.to_string()),
        expected.map_err(str::to_owned),
      );
    }

    fn text(text: &str, truncated: bool) -> FileContents {
      FileContents::Text {
        text: text.into(),
        truncated,
      }
    }

    let dir = TempDir::new().unwrap();

    let root = Utf8Path::from_path(dir.path()).unwrap();

    let worktree = root.join("foo");

    let half = usize::try_from(WorktreePath::LIMIT / 2).unwrap();

    std::fs::create_dir_all(worktree.join("bar")).unwrap();
    std::fs::write(root.join("baz"), "qux").unwrap();
    std::fs::write(worktree.join("foo"), "bar").unwrap();
    std::fs::write(worktree.join("bar/foo"), [0xff]).unwrap();
    std::fs::write(worktree.join("bar/baz"), "foo\0").unwrap();
    std::fs::write(worktree.join("qux"), format!("a{}", "é".repeat(half)))
      .unwrap();
    std::os::unix::fs::symlink("../baz", worktree.join("baz")).unwrap();
    std::os::unix::fs::symlink("foo", worktree.join("bob")).unwrap();

    case(&worktree, "foo", Ok((text("bar", false), 3)));
    case(&worktree, "bob", Ok((text("bar", false), 3)));
    case(&worktree, "bar/foo", Ok((FileContents::Binary, 1)));
    case(&worktree, "bar/baz", Ok((FileContents::Binary, 4)));
    case(
      &worktree,
      "qux",
      Ok((
        text(&format!("a{}", "é".repeat(half - 1)), true),
        WorktreePath::LIMIT + 1,
      )),
    );
    case(&worktree, "baz", Err("`baz` is outside the worktree"));
    case(&worktree, "../baz", Err("`../baz` is outside the worktree"));
    case(
      &worktree,
      "bar/../../baz",
      Err("`bar/../../baz` is outside the worktree"),
    );
    case(&worktree, "", Err("`` is outside the worktree"));
    case(
      &worktree,
      &format!("{root}/baz"),
      Err(&format!("`{root}/baz` is outside the worktree")),
    );
    case(
      &worktree,
      "bar",
      Err("`bar` is a directory or special file, not a regular file"),
    );
    case(
      &worktree,
      "corge",
      Err(&format!("failed to read `{worktree}/corge`")),
    );
  }
}
