use super::*;

#[derive(Debug, DeserializeFromStr, PartialEq)]
pub(crate) struct ClonePath(Utf8PathBuf);

impl ClonePath {
  pub(crate) async fn clone_into(
    &self,
    worktree: &Utf8Path,
    root: &Utf8Path,
  ) -> Result {
    let from = root.join(&self.0);

    let to = worktree.join(&self.0);

    tokio::task::spawn_blocking({
      let (from, to) = (from.clone(), to.clone());
      move || Self::reflink(&from, &to)
    })
    .await
    .map_err(io::Error::from)
    .flatten()
    .context(error::ClonePathFailed { from, to })
  }

  #[cfg(target_os = "macos")]
  fn reflink(from: &Utf8Path, to: &Utf8Path) -> io::Result<()> {
    rustix::fs::fclonefileat(
      std::fs::File::open(from)?,
      rustix::fs::CWD,
      to.as_std_path(),
      rustix::fs::CloneFlags::empty(),
    )?;

    Ok(())
  }

  #[cfg(not(target_os = "macos"))]
  fn reflink(_from: &Utf8Path, _to: &Utf8Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
  }
}

impl FromStr for ClonePath {
  type Err = Error;

  fn from_str(s: &str) -> Result<Self> {
    let path = Utf8PathBuf::from(s);

    ensure! {
      !s.is_empty()
        && path
          .components()
          .all(|component| matches!(component, Utf8Component::Normal(_))),
      error::ClonePathInvalid { path },
    }

    Ok(Self(path))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(s: &str, valid: bool) {
      assert_eq!(
        s.parse::<ClonePath>().map_err(|error| error.to_string()),
        if valid {
          Ok(ClonePath(s.into()))
        } else {
          Err(format!("clone path `{s}` is not a path inside the project"))
        },
      );
    }

    case("foo", true);
    case("foo/bar", true);
    case("", false);
    case(".", false);
    case("/foo", false);
    case("../foo", false);
    case("foo/../../bar", false);
  }
}
