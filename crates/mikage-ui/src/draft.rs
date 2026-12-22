use super::*;

static EMPTY: LazyLock<Draft> = LazyLock::new(Draft::default);

#[derive(Default)]
pub(crate) struct Draft {
  pub(crate) attachments: Vec<Attachment>,
  pub(crate) text: TextEdit,
}

impl Draft {
  pub(crate) fn before(self, later: Self) -> Self {
    let text = [&self.text.text, &later.text.text]
      .into_iter()
      .filter(|text| !text.trim().is_empty())
      .map(String::as_str)
      .collect::<Vec<&str>>()
      .join("\n\n");

    Self {
      attachments: self
        .attachments
        .into_iter()
        .chain(later.attachments)
        .collect(),
      text: TextEdit::new(text),
    }
  }

  pub(crate) fn empty() -> &'static Self {
    &EMPTY
  }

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
