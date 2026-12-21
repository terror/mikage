use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct QuotaPool {
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub description: Option<String>,
  pub id: String,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub label: Option<String>,
  pub meters: Vec<QuotaMeter>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub state: Option<QuotaState>,
}
