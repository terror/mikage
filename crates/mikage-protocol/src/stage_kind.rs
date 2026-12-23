use super::*;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum StageKind {
  Checkout,
  Command { command: String },
  Fetch,
}

impl From<WorktreeStage> for StageKind {
  fn from(stage: WorktreeStage) -> Self {
    match stage {
      WorktreeStage::CheckingOut => Self::Checkout,
      WorktreeStage::Fetching => Self::Fetch,
    }
  }
}
