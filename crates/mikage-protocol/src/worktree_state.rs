use super::*;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum WorktreeState {
  Adding,
  Cancelled,
  Failed { message: String },
  Ready,
  Removed,
  Setup,
}

impl WorktreeState {
  #[must_use]
  pub fn pending(&self) -> bool {
    match self {
      Self::Adding | Self::Setup => true,
      Self::Cancelled | Self::Failed { .. } | Self::Ready | Self::Removed => {
        false
      }
    }
  }
}
