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

  #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
  pub(crate) fn prompt(&self) -> Prompt {
    Prompt {
      attachments: self.attachments.clone(),
      text: self.text.text.clone(),
    }
  }
}

impl From<Prompt> for Draft {
  fn from(Prompt { attachments, text }: Prompt) -> Self {
    Self {
      attachments,
      text: TextEdit::new(text),
    }
  }
}
