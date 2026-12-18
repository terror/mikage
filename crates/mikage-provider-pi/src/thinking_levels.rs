use super::*;

#[derive(Debug, Deserialize)]
pub(crate) struct ThinkingLevels {
  pub(crate) levels: Vec<String>,
}
