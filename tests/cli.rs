use super::*;

#[must_use]
pub(crate) struct Cli {
  command: Command,
  stderr: Option<String>,
  stdout: Option<String>,
}

impl Cli {
  pub(crate) fn arg(mut self, arg: &(impl ToString + ?Sized)) -> Self {
    self.command.arg(arg.to_string());
    self
  }

  pub(crate) fn args(
    mut self,
    args: impl IntoIterator<Item = impl AsRef<OsStr>>,
  ) -> Self {
    self.command.args(args);
    self
  }

  #[track_caller]
  pub(crate) fn failure(self) {
    self.status(1);
  }

  #[track_caller]
  pub(crate) fn json(self) -> Value {
    serde_json::from_str(&self.read()).unwrap()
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
  pub(crate) fn read(mut self) -> String {
    assert_eq!(self.stdout, None);

    let output = self.command.output().unwrap();

    assert_eq!(
      (
        output.status.code(),
        String::from_utf8(output.stderr).unwrap(),
      ),
      (Some(0), self.stderr.unwrap_or_default()),
    );

    String::from_utf8(output.stdout).unwrap()
  }

  pub(crate) fn spawn(self) -> Process {
    Process::new(self.command, Duration::from_secs(5))
  }

  #[track_caller]
  fn status(mut self, code: i32) {
    let output = self.command.output().unwrap();

    assert_eq!(
      (
        output.status.code(),
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
      ),
      (
        Some(code),
        self.stdout.unwrap_or_default(),
        self.stderr.unwrap_or_default(),
      ),
    );
  }

  #[track_caller]
  pub(crate) fn stderr(mut self, stderr: impl Into<String>) -> Self {
    assert_eq!(self.stderr.replace(stderr.into()), None);
    self
  }

  #[track_caller]
  pub(crate) fn stdout(mut self, stdout: impl Into<String>) -> Self {
    assert_eq!(self.stdout.replace(stdout.into()), None);
    self
  }

  #[track_caller]
  pub(crate) fn success(self) {
    self.status(0);
  }
}
