use super::*;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Quota {
  pub pools: Vec<QuotaPool>,
}
