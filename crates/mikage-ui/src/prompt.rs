use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Prompt {
  pub(crate) attachments: Vec<Attachment>,
  pub(crate) text: String,
}
