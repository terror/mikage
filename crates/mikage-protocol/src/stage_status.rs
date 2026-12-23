use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum StageStatus {
  Cancelled,
  Done,
  Failed,
  Pending,
  Running,
  Skipped,
}
