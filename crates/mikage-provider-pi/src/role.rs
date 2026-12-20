use super::*;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) enum Role {
  Assistant,
  #[serde(other)]
  Unknown,
}
