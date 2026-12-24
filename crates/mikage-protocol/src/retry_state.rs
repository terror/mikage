use super::*;

#[derive(
  Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, VariantNames,
)]
#[serde(rename_all = "kebab-case", tag = "type")]
#[strum(serialize_all = "kebab-case")]
pub enum RetryState {
  Failed,
  Recovered,
  Retrying { wait: Option<u64> },
  Stopped,
}
