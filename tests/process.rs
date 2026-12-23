use super::*;

#[must_use]
pub(crate) struct Process {
  child: Child,
  stderr: Stream,
  stdout: Stream,
}

impl Process {
  #[track_caller]
  pub(crate) fn end(&mut self) -> (Option<i32>, String, String) {
    let stdout = self.stdout.rest();

    let stderr = self.stderr.rest();

    (self.child.wait().unwrap().code(), stdout, stderr)
  }

  #[track_caller]
  pub(crate) fn fifo(path: &Path) -> Self {
    let mut command = Command::new("mkfifo");

    command.arg(path);

    Cli::new(command).success();

    let mut command = Command::new("cat");

    command.arg(path);

    Cli::new(command).spawn()
  }

  #[track_caller]
  pub(crate) fn finish(mut self) -> String {
    let (code, stdout, stderr) = self.end();

    assert_eq!((code, stderr), (Some(0), String::new()));

    stdout
  }

  pub(crate) fn kill(&mut self) {
    self.child.kill().ok();
    self.child.wait().ok();
  }

  #[track_caller]
  pub(crate) fn line(mut self, prefix: &str) -> Self {
    self.stdout.line(prefix);
    self
  }

  #[track_caller]
  pub(crate) fn logs(mut self, prefix: &str) -> Self {
    self.stderr.line(prefix);
    self
  }

  #[track_caller]
  pub(crate) fn new(mut command: Command, deadline: Duration) -> Self {
    let mut child = command
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(Stdio::piped())
      .spawn()
      .unwrap();

    Self {
      stderr: Stream::new(child.stderr.take().unwrap(), deadline),
      stdout: Stream::new(child.stdout.take().unwrap(), deadline),
      child,
    }
  }

  #[track_caller]
  pub(crate) fn reads(mut self, expected: &str) -> Self {
    self.stdout.reads(expected);
    self
  }

  #[track_caller]
  pub(crate) fn signal(self, signal: &str) -> Self {
    assert!(
      Command::new("kill")
        .args([&format!("-{signal}"), &self.child.id().to_string()])
        .status()
        .unwrap()
        .success()
    );

    self
  }

  #[track_caller]
  pub(crate) fn success(self) {
    assert_eq!(self.finish(), "");
  }

  #[track_caller]
  pub(crate) fn write(mut self, input: &str) -> Self {
    self
      .child
      .stdin
      .as_mut()
      .unwrap()
      .write_all(input.as_bytes())
      .unwrap();

    self
  }
}

impl Drop for Process {
  fn drop(&mut self) {
    self.kill();
  }
}
