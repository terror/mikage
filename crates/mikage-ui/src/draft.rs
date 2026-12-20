use super::*;

#[derive(Default)]
pub(crate) struct Draft {
  pub(crate) attachments: Vec<Attachment>,
  pub(crate) text: TextEdit,
}

impl Draft {
  pub(crate) fn is_empty(&self) -> bool {
    self.attachments.is_empty() && self.text.text.trim().is_empty()
  }
}
