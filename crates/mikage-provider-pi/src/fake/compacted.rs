use super::*;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Compacted {
  pub(crate) estimated_tokens_after: u64,
  pub(crate) tokens_before: u64,
}
