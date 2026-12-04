use super::*;

pub(crate) struct TestServer {
  directory: TempDir,
}

impl TestServer {
  pub(crate) async fn attach(
    &self,
  ) -> (Client, mpsc::UnboundedReceiver<Result<Update>>) {
    timeout(
      Duration::from_secs(5),
      Client::attach(Some(&self.socket()), "foo"),
    )
    .await
    .unwrap()
    .unwrap()
  }

  pub(crate) fn new(command: &[&str]) -> Self {
    let server = Self {
      directory: tempfile::tempdir().unwrap(),
    };

    server.tmux(
      &[
        &[
          "-f",
          "/dev/null",
          "new-session",
          "-d",
          "-s",
          "foo",
          "-n",
          "bar",
          "-x",
          "40",
          "-y",
          "10",
        ],
        command,
      ]
      .concat(),
    );

    server.tmux(&["run-shell", "-b", "-d", "20", "-C", "kill-server"]);

    server
  }

  pub(crate) fn socket(&self) -> PathBuf {
    self.directory.path().join("socket")
  }

  pub(crate) fn tmux(&self, arguments: &[&str]) {
    assert!(
      process::Command::new("tmux")
        .arg("-S")
        .arg(self.socket())
        .args(arguments)
        .status()
        .unwrap()
        .success()
    );
  }
}

impl Drop for TestServer {
  fn drop(&mut self) {
    process::Command::new("tmux")
      .arg("-S")
      .arg(self.socket())
      .arg("kill-server")
      .stderr(Stdio::null())
      .status()
      .unwrap();
  }
}
