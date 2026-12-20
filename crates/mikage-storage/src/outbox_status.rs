use super::*;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum OutboxStatus {
  Done,
  Failed,
  Pending,
  Running,
}
