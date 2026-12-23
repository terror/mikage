use super::*;

static EMPTY: LazyLock<Draft> = LazyLock::new(Draft::default);

#[derive(Default)]
pub(crate) struct Draft {
  pub(crate) attachments: Vec<Attachment>,
  pub(crate) fresh: bool,
  pub(crate) review: Review,
  pub(crate) text: TextEdit,
}

impl Draft {
  pub(crate) fn before(self, later: Self) -> Self {
    let focused = self.text.focused || later.text.focused;

    let text = [&self.text.text, &later.text.text]
      .into_iter()
      .filter(|text| !text.trim().is_empty())
      .map(String::as_str)
      .collect::<Vec<&str>>()
      .join("\n\n");

    let mut text = TextEdit::new(text);

    text.focused = focused;

    Self {
      attachments: self
        .attachments
        .into_iter()
        .chain(later.attachments)
        .collect(),
      fresh: self.fresh || later.fresh,
      review: self.review.before(later.review),
      text,
    }
  }

  pub(crate) fn empty() -> &'static Self {
    &EMPTY
  }

  pub(crate) fn has_message(&self) -> bool {
    !self.attachments.is_empty()
      || !self.review.comments.is_empty()
      || !self.text.text.trim().is_empty()
  }

  pub(crate) fn is_empty(&self) -> bool {
    !self.fresh && !self.has_message() && self.review.writing.is_none()
  }

  #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
  pub(crate) fn prompt(&self) -> Prompt {
    Prompt {
      attachments: self.attachments.clone(),
      fresh: self.fresh,
      text: self.text.text.clone(),
    }
  }
}

impl From<Prompt> for Draft {
  fn from(
    Prompt {
      attachments,
      fresh,
      text,
    }: Prompt,
  ) -> Self {
    Self {
      attachments,
      fresh,
      review: Review::default(),
      text: TextEdit::new(text),
    }
  }
}
