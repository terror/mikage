use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum WorktreeState {
  Adding,
  Failed { message: String },
  Ready,
  Removed,
  Setup { command: String },
}

impl WorktreeState {
  #[must_use]
  pub fn pending(&self) -> bool {
    matches!(self, Self::Adding | Self::Setup { .. })
  }
}
