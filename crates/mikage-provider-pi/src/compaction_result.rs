use super::*;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CompactionResult {
  pub(crate) estimated_tokens_after: Option<u64>,
  pub(crate) tokens_before: u64,
}
