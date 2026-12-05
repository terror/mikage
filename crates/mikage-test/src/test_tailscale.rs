use super::*;

pub struct TestTailscale {
  directory: TempDir,
}

impl TestTailscale {
  #[must_use]
  pub fn calls(&self) -> Vec<String> {
    fs::read_to_string(self.directory.path().join("calls"))
      .unwrap_or_default()
      .lines()
      .map(Into::into)
      .collect()
  }

  pub fn hang(&self, command: &str) {
    assert!(
      process::Command::new("mkfifo")
        .arg(self.directory.path().join(command))
        .status()
        .unwrap()
        .success()
    );
  }

  #[must_use]
  pub fn program(&self) -> PathBuf {
    self.directory.path().join("tailscale")
  }

  pub fn reply(&self, command: &str, output: &str) {
    fs::write(self.directory.path().join(command), output).unwrap();
  }
}

impl Default for TestTailscale {
  fn default() -> Self {
    let directory = tempfile::tempdir().unwrap();

    symlink(
      concat!(env!("CARGO_MANIFEST_DIR"), "/tailscale"),
      directory.path().join("tailscale"),
    )
    .unwrap();

    Self { directory }
  }
}
