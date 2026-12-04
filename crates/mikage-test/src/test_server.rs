use super::*;

pub struct TestServer {
  directory: TempDir,
}

impl TestServer {
  #[must_use]
  pub fn echo() -> Self {
    let server =
      Self::new(&["sh", "-c", "stty raw -echo && printf foo && exec cat"]);

    while server.output(&["display-message", "-p", "-t", "%0", "#{cursor_x}"])
      != b"3\n"
    {
      thread::sleep(Duration::from_millis(5));
    }

    server
  }

  pub fn keys(&self, data: &[u8]) {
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

  #[must_use]
  pub fn new(command: &[&str]) -> Self {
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

  #[must_use]
  pub fn output(&self, arguments: &[&str]) -> Vec<u8> {
    let output = process::Command::new("tmux")
      .arg("-S")
      .arg(self.socket())
      .args(arguments)
      .output()
      .unwrap();

    assert!(output.status.success());

    output.stdout
  }

  #[must_use]
  pub fn socket(&self) -> PathBuf {
    self.directory.path().join("socket")
  }

  pub fn tmux(&self, arguments: &[&str]) {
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
