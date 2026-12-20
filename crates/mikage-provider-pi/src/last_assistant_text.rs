use super::*;

#[derive(Debug, Deserialize)]
pub(crate) struct LastAssistantText {
  pub(crate) text: Option<String>,
}
