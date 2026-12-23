use super::*;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum RetryState {
  Failed,
  Recovered,
  Retrying { wait: Option<u64> },
  Stopped,
}
