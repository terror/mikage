use super::*;

#[derive(Debug, Default)]
pub(crate) struct Impairment {
  pub(crate) delay: u8,
  pub(crate) duplicate: u8,
  pub(crate) jitter: u8,
  pub(crate) loss: u8,
  pub(crate) reorder: u8,
}

impl Impairment {
  pub(crate) fn apply(&self) {
    assert!(
      process::Command::new("tc")
        .args(["qdisc", "replace", "dev", "lo", "root", "netem"])
        .args(self.to_string().split_whitespace())
        .status()
        .unwrap()
        .success()
    );
  }
}

impl Display for Impairment {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(
      f,
      "delay {}ms {}ms loss {}% duplicate {}% reorder {}%",
      self.delay, self.jitter, self.loss, self.duplicate, self.reorder,
    )
  }
}
