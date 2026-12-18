use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct FileChange {
  pub additions: u64,
  pub deletions: u64,
  pub path: String,
}
