use super::*;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum DialogMethod {
  Confirm,
  Editor,
  Input,
  Select,
  #[serde(other)]
  Unknown,
}
