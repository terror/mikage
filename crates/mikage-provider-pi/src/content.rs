use super::*;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub(crate) enum Content {
  Text {
    text: String,
  },
  #[serde(other)]
  Unknown,
}
