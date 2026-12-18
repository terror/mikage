use super::*;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct State {
  pub(crate) message_count: u64,
  pub(crate) model: Option<Model>,
  pub(crate) session_id: String,
  pub(crate) thinking_level: String,
}
