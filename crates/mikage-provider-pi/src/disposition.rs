use super::*;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Disposition {
  Handled,
  Queued,
  #[default]
  #[serde(other)]
  Unknown,
}
