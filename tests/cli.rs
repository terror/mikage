use super::*;

pub(crate) struct Cli {
  command: Command,
  stderr: Option<String>,
  stdout: Option<String>,
}

impl Cli {
  pub(crate) fn args(
    mut self,
    args: impl IntoIterator<Item = impl AsRef<OsStr>>,
  ) -> Self {
    self.command.args(args);
    self
  }

  #[track_caller]
  pub(crate) fn failure(self) -> String {
    self.run(false).1
  }

  #[track_caller]
  pub(crate) fn json(self) -> Value {
    serde_json::from_str(&self.success()).unwrap()
  }

  pub(crate) fn new(command: Command) -> Self {
    Self {
      command,
      stderr: None,
      stdout: None,
    }
  }

  pub(crate) fn output(mut self) -> Output {
    self.command.output().unwrap()
  }

  #[track_caller]
  fn run(mut self, success: bool) -> (String, String) {
    let output = self.command.output().unwrap();

    let stdout = String::from_utf8(output.stdout).unwrap();

    let stderr = String::from_utf8(output.stderr).unwrap();

    assert_eq!(output.status.success(), success, "{stdout}{stderr}");

    if let Some(expected) = self.stdout {
      assert_eq!(stdout, expected);
    }

    if let Some(expected) = self.stderr {
      assert_eq!(stderr, expected);
    }

    (stdout, stderr)
  }

  pub(crate) fn spawn(mut self) -> Child {
    self
      .command
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .spawn()
      .unwrap()
  }

  pub(crate) fn stderr(mut self, stderr: impl Into<String>) -> Self {
    self.stderr = Some(stderr.into());
    self
  }

  pub(crate) fn stdout(mut self, stdout: impl Into<String>) -> Self {
    self.stdout = Some(stdout.into());
    self
  }

  #[track_caller]
  pub(crate) fn success(self) -> String {
    self.run(true).0
  }
}
