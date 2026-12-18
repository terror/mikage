use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Record {
  pub event: Event,
  pub sequence: u64,
}
