use super::*;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Usage {
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub context: Option<ContextWindow>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub cost: Option<Cost>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub model: Option<String>,
  pub tokens: Tokens,
}
