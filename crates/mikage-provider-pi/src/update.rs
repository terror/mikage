use super::*;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub(crate) enum Update {
  TextDelta {
    delta: String,
  },
  ThinkingDelta {
    delta: String,
  },
  #[serde(other)]
  Unknown,
}
