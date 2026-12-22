use super::*;

#[skip_serializing_none]
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Usage {
  pub context: Option<ContextWindow>,
  pub cost: Option<Cost>,
  pub model: Option<String>,
  pub tokens: Tokens,
}
