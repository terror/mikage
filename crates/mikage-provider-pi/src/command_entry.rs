use super::*;

#[derive(Debug, Deserialize)]
pub(crate) struct CommandEntry {
  #[serde(default)]
  pub(crate) description: Option<String>,
  pub(crate) name: String,
}
