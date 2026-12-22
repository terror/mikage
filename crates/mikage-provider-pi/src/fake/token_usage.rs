use super::*;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TokenUsage {
  cache_read: u64,
  cache_write: u64,
  cost: Cost,
  input: u64,
  output: u64,
  reasoning: u64,
}

impl Default for TokenUsage {
  fn default() -> Self {
    Self {
      cache_read: 8,
      cache_write: 16,
      cost: Cost { total: 0.5 },
      input: 2,
      output: 4,
      reasoning: 1,
    }
  }
}
