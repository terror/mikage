use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Cost {
  pub amount: f64,
  pub currency: String,
}
