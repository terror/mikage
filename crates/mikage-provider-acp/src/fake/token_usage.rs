use super::*;

#[derive(Serialize)]
pub(crate) struct TokenUsage {
  #[serde(rename = "cachedReadTokens")]
  cache_read: u64,
  #[serde(rename = "cachedWriteTokens")]
  cache_write: u64,
  #[serde(rename = "inputTokens")]
  input: u64,
  #[serde(rename = "outputTokens")]
  output: u64,
  #[serde(rename = "totalTokens")]
  total: u64,
}

impl TokenUsage {
  pub(crate) const FOO: Self = Self {
    cache_read: 8,
    cache_write: 16,
    input: 2,
    output: 4,
    total: 30,
  };
}
