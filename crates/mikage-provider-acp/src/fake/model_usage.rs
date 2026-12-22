use super::*;

#[derive(Serialize)]
pub(crate) struct ModelUsage {
  pub(crate) model: &'static str,
  pub(crate) token_count: TokenUsage,
}
