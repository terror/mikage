use super::*;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum PiStopReason {
  Error,
  Length,
  #[serde(other)]
  Unknown,
}
