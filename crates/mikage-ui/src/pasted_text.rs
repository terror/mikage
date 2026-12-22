use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct PastedText<'a>(pub(crate) &'a str);

impl PastedText<'_> {
  pub(crate) const FILE: &'static str = "pasted-text.txt";

  pub(crate) const LARGE: usize = 32 * 1024;

  pub(crate) fn is_large(&self) -> bool {
    self.0.len() >= Self::LARGE
  }

  pub(crate) fn notice(&self) -> String {
    format!(
      "Large paste attached as {} · {} · Use ⌘⇧V to keep a large paste inline.",
      Self::FILE,
      Bytes(self.0.len() as u64),
    )
  }
}
