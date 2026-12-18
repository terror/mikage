use {super::*, tokio::process::Command};

#[derive(Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(crate) struct Setup {
  #[serde(default)]
  setup: Vec<String>,
}

impl Setup {
  const OUTPUT: usize = 20;

  const PATH: &str = ".mikage.toml";

  pub(crate) fn commands(&self) -> &[String] {
    &self.setup
  }

  pub(crate) async fn load(worktree: &Utf8Path) -> Result<Self> {
    let path = worktree.join(Self::PATH);

    let text = match tokio::fs::read_to_string(&path).await {
      Err(error) if error.kind() == io::ErrorKind::NotFound => {
        return Ok(Self::default());
      }
      result => result.context(error::SetupRead { path: &path })?,
    };

    toml::from_str(&text).context(error::SetupParse { path })
  }

  pub(crate) async fn run(
    command: &str,
    worktree: &Utf8Path,
    root: &Utf8Path,
  ) -> Result {
    let output = Command::new("sh")
      .arg("-c")
      .arg(command)
      .current_dir(worktree)
      .env("MIKAGE_ROOT", root)
      .env("MIKAGE_WORKTREE", worktree)
      .stdin(process::Stdio::null())
      .kill_on_drop(true)
      .output()
      .await
      .context(error::SetupSpawn { command })?;

    if output.status.success() {
      return Ok(());
    }

    let text = [output.stdout, output.stderr]
      .into_iter()
      .filter_map(|bytes| String::from_utf8(bytes).ok())
      .collect::<String>();

    let lines = text.lines().collect::<Vec<&str>>();

    error::SetupCommand {
      command,
      output: lines[lines.len().saturating_sub(Self::OUTPUT)..].join("\n"),
      status: output.status,
    }
    .fail()
  }
}

#[cfg(test)]
mod tests {
  use {super::*, tempfile::TempDir};

  #[tokio::test]
  async fn load() {
    let dir = TempDir::new().unwrap();

    let path = Utf8Path::from_path(dir.path()).unwrap();

    assert_eq!(Setup::load(path).await.unwrap(), Setup::default());

    std::fs::write(path.join(".mikage.toml"), "setup = [\"foo\"]").unwrap();

    assert_eq!(
      Setup::load(path).await.unwrap(),
      Setup {
        setup: vec!["foo".into()],
      },
    );

    std::fs::write(path.join(".mikage.toml"), "bar = 1").unwrap();

    assert_eq!(
      Setup::load(path).await.unwrap_err().to_string(),
      format!("failed to parse `{path}/.mikage.toml`"),
    );
  }

  #[tokio::test]
  async fn run() {
    let dir = TempDir::new().unwrap();

    let path = Utf8Path::from_path(dir.path()).unwrap();

    Setup::run("echo $MIKAGE_ROOT > foo", path, "/bar".into())
      .await
      .unwrap();

    assert_eq!(std::fs::read_to_string(path.join("foo")).unwrap(), "/bar\n");

    assert_eq!(
      Setup::run("echo baz; exit 3", path, "/bar".into())
        .await
        .unwrap_err()
        .to_string(),
      "setup command `echo baz; exit 3` failed with exit status: 3\nbaz",
    );
  }
}
