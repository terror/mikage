use {super::*, tokio::process};

#[derive(Debug, Deserialize, PartialEq)]
pub(crate) struct SetupCommand(pub(crate) String);

impl SetupCommand {
  const OUTPUT: usize = 20;

  pub(crate) async fn run(
    &self,
    worktree: &Utf8Path,
    root: &Utf8Path,
    cancelled: impl Future<Output = ()>,
    mut report: impl FnMut(&[String]) + Send,
  ) -> Result<SetupOutcome> {
    let process = Process::spawn(
      process::Command::new("/bin/sh")
        .arg("-c")
        .arg(&self.0)
        .current_dir(worktree)
        .env("MIKAGE_ROOT", root)
        .env("MIKAGE_WORKTREE", worktree),
      Stdio::piped(),
    )
    .context(error::SetupSpawn { command: &self.0 })?;

    let mut output = Vec::new();

    let status = Watched(process)
      .run(cancelled, |lines| {
        report(&lines);

        output.extend(lines);

        output.drain(..output.len().saturating_sub(Self::OUTPUT));
      })
      .await
      .context(error::SetupSpawn { command: &self.0 })?;

    let Some(status) = status else {
      return Ok(SetupOutcome::Cancelled);
    };

    if status.success() {
      return Ok(SetupOutcome::Finished);
    }

    error::SetupFailed {
      command: &self.0,
      output: output.join("\n"),
      status,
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

    let run = async |command: &str| {
      SetupCommand(command.into())
        .run(path, "/bar".into(), std::future::pending(), |_| {})
        .await
    };

    assert_eq!(
      run("echo $MIKAGE_ROOT > foo").await.unwrap(),
      SetupOutcome::Finished,
    );

    assert_eq!(std::fs::read_to_string(path.join("foo")).unwrap(), "/bar\n");

    run("sleep 60 &").await.unwrap();

    assert_eq!(
      run("echo baz; exit 3").await.unwrap_err().to_string(),
      "setup command `echo baz; exit 3` failed with exit status: 3\nbaz",
    );

    let mut reported = Vec::new();

    assert_eq!(
      SetupCommand("echo foo; sleep 60".into())
        .run(path, "/bar".into(), async {}, |lines| {
          reported.extend_from_slice(lines);
        })
        .await
        .unwrap(),
      SetupOutcome::Cancelled,
    );

    assert_eq!(reported, Vec::<String>::new());
  }
}
