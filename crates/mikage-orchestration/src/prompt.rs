use super::*;

pub(crate) struct Prompt {
  pub(crate) attachments: Vec<Attachment>,
  pub(crate) mode: SendMode,
  pub(crate) origin: Origin,
  pub(crate) text: String,
}
