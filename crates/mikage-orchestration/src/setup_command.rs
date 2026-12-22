use {super::*, tokio::process};

#[derive(Debug, Deserialize, PartialEq)]
pub(crate) struct SetupCommand(pub(crate) String);

impl SetupCommand {
  const OUTPUT: usize = 20;

  pub(crate) async fn run(
    &self,
    worktree: &Utf8Path,
    root: &Utf8Path,
  ) -> Result {
    let process = Process::spawn(
      process::Command::new("sh")
        .arg("-c")
        .arg(&self.0)
        .current_dir(worktree)
        .env("MIKAGE_ROOT", root)
        .env("MIKAGE_WORKTREE", worktree),
      Stdio::piped(),
    )
    .context(error::SetupSpawn { command: &self.0 })?;

    let output = process
      .output(&[])
      .await
      .context(error::SetupSpawn { command: &self.0 })?;

    if output.status.success() {
      return Ok(());
    }

    let text = [output.stdout, output.stderr]
      .into_iter()
      .filter_map(|bytes| String::from_utf8(bytes).ok())
      .collect::<String>();

    let lines = text.lines().collect::<Vec<&str>>();

    error::SetupFailed {
      command: &self.0,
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
  async fn run() {
    let dir = TempDir::new().unwrap();

    let path = Utf8Path::from_path(dir.path()).unwrap();

    SetupCommand("echo $MIKAGE_ROOT > foo".into())
      .run(path, "/bar".into())
      .await
      .unwrap();

    assert_eq!(std::fs::read_to_string(path.join("foo")).unwrap(), "/bar\n");

    SetupCommand("sleep 60 &".into())
      .run(path, "/bar".into())
      .await
      .unwrap();

    assert_eq!(
      SetupCommand("echo baz; exit 3".into())
        .run(path, "/bar".into())
        .await
        .unwrap_err()
        .to_string(),
      "setup command `echo baz; exit 3` failed with exit status: 3\nbaz",
    );
  }
}
