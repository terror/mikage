use super::*;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum CommitState {
  Committed { commit: String, pushed: bool },
  Committing { phase: CommitPhase },
  Failed { message: String },
}

impl CommitState {
  #[must_use]
  pub fn pending(&self) -> bool {
    match self {
      Self::Committing { .. } => true,
      Self::Committed { .. } | Self::Failed { .. } => false,
    }
  }
}
