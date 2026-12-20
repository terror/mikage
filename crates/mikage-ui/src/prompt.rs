use super::*;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub(crate) struct Prompt {
  pub(crate) attachments: Vec<Attachment>,
  pub(crate) text: String,
}
