use super::*;

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct DiffOptions {
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub base: Option<String>,
  pub ignore_whitespace: bool,
  pub scope: DiffScope,
}
