use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct TurnInput {
  pub attachments: Vec<Attachment>,
  pub run: RunId,
  pub text: String,
}

impl TurnInput {
  #[must_use]
  pub fn new(run: RunId, text: impl Into<String>) -> Self {
    Self {
      attachments: Vec::new(),
      run,
      text: text.into(),
    }
  }
}
