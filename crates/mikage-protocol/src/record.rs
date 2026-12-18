use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Record {
  pub at: Option<Timestamp>,
  pub event: Event,
  pub sequence: u64,
}
