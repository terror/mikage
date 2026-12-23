use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct Launch {
  pub(crate) arguments: Vec<String>,
  pub(crate) program: Utf8PathBuf,
}

impl Launch {
  pub(crate) fn run(self) {
    let mut command = std::process::Command::new(self.program);

    command
      .args(self.arguments)
      .stdin(std::process::Stdio::null())
      .stdout(std::process::Stdio::null())
      .stderr(std::process::Stdio::null());

    thread::spawn(move || command.status());
  }
}
