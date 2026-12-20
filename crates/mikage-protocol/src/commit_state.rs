use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum CommitState {
  Committed {
    commit: String,
    pushed: bool,
  },
  Committing {
    phase: CommitPhase,
    pr: bool,
    push: bool,
  },
  Failed {
    message: String,
  },
}
