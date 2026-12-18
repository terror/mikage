use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct PlanEntry {
  pub content: String,
  pub status: PlanStatus,
}
