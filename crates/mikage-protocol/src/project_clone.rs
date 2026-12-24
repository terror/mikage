use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectClone {
  pub root: Utf8PathBuf,
  pub state: CloneState,
  pub url: CloneUrl,
}

impl ProjectClone {
  #[must_use]
  pub fn cloning(&self) -> bool {
    self.state.pending()
  }

  #[must_use]
  pub fn name(&self) -> &str {
    self.root.file_name().unwrap_or(self.root.as_str())
  }
}
