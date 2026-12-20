use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TextCommand {
  #[serde(default)]
  pub args: Vec<String>,
  pub model: Option<String>,
  pub program: String,
}
