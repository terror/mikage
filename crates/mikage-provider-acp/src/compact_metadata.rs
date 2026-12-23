use super::*;

#[derive(Debug, Deserialize)]
pub(crate) struct CompactMetadata {
  pub(crate) post_tokens: Option<u64>,
  pub(crate) pre_tokens: u64,
}
