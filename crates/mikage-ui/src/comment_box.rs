use super::*;

pub(crate) struct CommentBox {
  pub(crate) id: ReviewCommentId,
  pub(crate) quote: Quote,
  pub(crate) text: TextEdit,
}

impl CommentBox {
  pub(crate) fn is_blank(&self) -> bool {
    self.text.text.trim().is_empty()
  }

  pub(crate) fn new(quote: Quote) -> Self {
    Self {
      id: ReviewCommentId::generate(),
      quote,
      text: TextEdit::default(),
    }
  }
}

impl From<&ReviewComment> for CommentBox {
  fn from(comment: &ReviewComment) -> Self {
    Self {
      id: comment.id,
      quote: comment.quote.clone(),
      text: TextEdit::new(comment.text.clone()),
    }
  }
}
