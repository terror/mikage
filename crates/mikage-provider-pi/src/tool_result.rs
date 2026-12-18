use super::*;

#[derive(Debug, Deserialize)]
pub(crate) struct ToolResult {
  #[serde(default)]
  pub(crate) content: Vec<Content>,
}
