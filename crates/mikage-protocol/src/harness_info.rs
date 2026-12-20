use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct HarnessInfo {
  pub label: String,
  pub name: HarnessName,
}
