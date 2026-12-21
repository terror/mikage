use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct QuotaMeter {
  pub id: String,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub label: Option<String>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub remaining: Option<f64>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub resets: Option<Timestamp>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub unit: Option<String>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub used: Option<f64>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub window: Option<u64>,
}
