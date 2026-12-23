use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Target {
  pub(crate) path: Utf8PathBuf,
  pub(crate) position: Option<Position>,
  pub(crate) root: Option<Utf8PathBuf>,
}

impl Target {
  pub(crate) fn new(path: impl Into<Utf8PathBuf>) -> Self {
    Self {
      path: path.into(),
      position: None,
      root: None,
    }
  }

  pub(crate) fn position(self, position: Option<Position>) -> Self {
    Self { position, ..self }
  }

  pub(crate) fn root(self, root: Option<Utf8PathBuf>) -> Self {
    Self { root, ..self }
  }
}
