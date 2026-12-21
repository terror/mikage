use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct FileDiff {
  pub additions: u64,
  pub deletions: u64,
  pub patch: String,
  pub path: String,
  pub truncated: bool,
}

impl FileDiff {
  pub fn change(&self) -> FileChange {
    FileChange {
      additions: self.additions,
      deletions: self.deletions,
      path: self.path.clone(),
    }
  }
}
