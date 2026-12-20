use super::*;

pub(crate) struct Prompt {
  pub(crate) attachments: Vec<Attachment>,
  pub(crate) origin: Origin,
  pub(crate) steer: bool,
  pub(crate) text: String,
}
