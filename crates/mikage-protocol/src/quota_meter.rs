use super::*;

#[skip_serializing_none]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct QuotaMeter {
  pub id: String,
  pub label: Option<String>,
  pub remaining: Option<f64>,
  pub resets: Option<Timestamp>,
  pub unit: Option<String>,
  pub used: Option<f64>,
  pub window: Option<u64>,
}
