use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct CleanupEntry {
  pub outcome: CleanupOutcome,
  pub path: Utf8PathBuf,
  pub thread: ThreadId,
}
