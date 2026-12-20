use super::*;

pub(crate) struct Group {
  pub(crate) split: Split,
  pub(crate) terminals: Vec<Terminal>,
}

impl Group {
  pub(crate) fn label(&self) -> &'static str {
    if self.terminals.len() > 1 {
      self.split.label()
    } else {
      "Single"
    }
  }
}
