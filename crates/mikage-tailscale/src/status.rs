use super::*;

#[derive(Debug, Deserialize, PartialEq)]
pub struct Status {
  #[serde(rename = "Self")]
  pub machine: Machine,
}
