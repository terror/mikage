use super::*;

#[skip_serializing_none]
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct DiffOptions {
  pub base: Option<String>,
  pub ignore_whitespace: bool,
  pub scope: DiffScope,
}
