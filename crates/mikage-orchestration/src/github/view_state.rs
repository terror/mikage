use super::*;

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum ViewState {
  Closed,
  Merged,
  Open,
}
