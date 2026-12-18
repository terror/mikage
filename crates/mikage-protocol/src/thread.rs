use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Thread {
  #[serde(default)]
  pub base: Option<String>,
  #[serde(default)]
  pub changes: Vec<FileChange>,
  #[serde(default)]
  pub config: BTreeMap<String, String>,
  pub harness: Option<HarnessName>,
  #[serde(default)]
  pub parent: Option<ThreadId>,
  pub project: ProjectId,
  pub state: ThreadState,
  pub title: String,
  pub worktree: Utf8PathBuf,
  pub worktree_state: WorktreeState,
}
