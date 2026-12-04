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

  pub(crate) fn echo() -> Self {
    let server =
      Self::new(&["sh", "-c", "stty raw -echo && printf foo && exec cat"]);

    while server.output(&["display-message", "-p", "-t", "%0", "#{cursor_x}"])
      != b"3\n"
    {
      thread::sleep(Duration::from_millis(5));
    }

    server
  }

  pub(crate) fn keys(&self, data: &[u8]) {
    let keys = data
      .iter()
      .map(|byte| format!("{byte:02x}"))
      .collect::<Vec<String>>();

    self.tmux(
      &[
        ["send-keys", "-t", "%0", "-H"].as_slice(),
        &keys.iter().map(String::as_str).collect::<Vec<&str>>(),
      ]
      .concat(),
    );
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

  pub(crate) fn output(&self, arguments: &[&str]) -> Vec<u8> {
    let output = process::Command::new("tmux")
      .arg("-S")
      .arg(self.socket())
      .args(arguments)
      .output()
      .unwrap();

    assert!(output.status.success());

    output.stdout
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
