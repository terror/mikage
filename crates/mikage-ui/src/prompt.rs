use super::*;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub(crate) struct Prompt {
  pub(crate) attachments: Vec<Attachment>,
  #[serde(default, skip_serializing_if = "std::ops::Not::not")]
  pub(crate) fresh: bool,
  pub(crate) text: String,
}
