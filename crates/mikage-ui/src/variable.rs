use super::*;

#[derive(Debug, Default)]
pub(crate) struct Variable {
  pub(crate) hidden: SecretInput,
  pub(crate) name: TextEdit,
  pub(crate) secret: bool,
  pub(crate) value: TextEdit,
}

impl Variable {
  pub(crate) fn plain(name: &str, value: &str) -> Self {
    Self {
      name: TextEdit::new(name),
      value: TextEdit::new(value),
      ..Self::default()
    }
  }

  pub(crate) fn stored(name: &str) -> Self {
    Self {
      name: TextEdit::new(name),
      secret: true,
      ..Self::default()
    }
  }

  pub(crate) fn toggle(&mut self) {
    self.secret = !self.secret;
  }
}
