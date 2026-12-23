use super::*;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum QueueState {
  #[default]
  Flowing,
  Paused,
  Resuming {
    at: Timestamp,
  },
}
