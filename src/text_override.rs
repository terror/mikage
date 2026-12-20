use super::*;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TextOverride {
  pub(crate) model: Option<String>,
}
