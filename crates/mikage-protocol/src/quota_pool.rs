use super::*;

#[skip_serializing_none]
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct QuotaPool {
  pub description: Option<String>,
  pub id: String,
  pub label: Option<String>,
  pub meters: Vec<QuotaMeter>,
  pub state: Option<QuotaState>,
}
