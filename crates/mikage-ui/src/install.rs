use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Install {
  Cargo,
  #[default]
  Direct,
  Homebrew,
}

impl Install {
  pub(crate) fn command(self, version: Version) -> Option<String> {
    match self {
      Self::Cargo => Some(format!(
        "cargo install --locked --git https://github.com/terror/mikage --tag {version} mikage mikage-desktop",
      )),
      Self::Direct => None,
      Self::Homebrew => Some("brew upgrade terror/tap/mikage".into()),
    }
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn locate() -> Result<Self> {
    Ok(Self::of(
      &env::current_exe()
        .and_then(std::fs::canonicalize)
        .context(error::CurrentExe)?,
    ))
  }

  pub(crate) fn of(program: &Path) -> Self {
    let names = program.iter().collect::<Vec<_>>();

    match names.as_slice() {
      [.., home, bin, _] if *home == ".cargo" && *bin == "bin" => Self::Cargo,
      _ if names.iter().any(|name| *name == "Cellar") => Self::Homebrew,
      _ => Self::Direct,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn command() {
    #[track_caller]
    fn case(install: Install, expected: Option<&str>) {
      assert_eq!(
        install.command("1.2.3".parse().unwrap()).as_deref(),
        expected,
      );
    }

    case(
      Install::Cargo,
      Some(
        "cargo install --locked --git https://github.com/terror/mikage --tag 1.2.3 mikage mikage-desktop",
      ),
    );
    case(Install::Direct, None);
    case(Install::Homebrew, Some("brew upgrade terror/tap/mikage"));
  }

  #[test]
  fn of() {
    #[track_caller]
    fn case(program: &str, expected: Install) {
      assert_eq!(Install::of(Path::new(program)), expected);
    }

    case("/foo/.cargo/bin/bar", Install::Cargo);
    case("/foo/.cargo/bar", Install::Direct);
    case("/foo/Cellar/bar/1.2.3/bin/baz", Install::Homebrew);
    case("/foo/Bar.app/Contents/MacOS/baz", Install::Direct);
  }
}
