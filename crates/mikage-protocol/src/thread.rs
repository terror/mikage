use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Thread {
  pub base: Option<String>,
  pub changes: Vec<FileChange>,
  pub config: BTreeMap<String, String>,
  pub harness: Option<HarnessName>,
  pub parent: Option<ThreadId>,
  pub project: ProjectId,
  pub state: ThreadState,
  pub title: String,
  pub viewed: Option<RunId>,
  pub worktree: Utf8PathBuf,
  pub worktree_state: WorktreeState,
}
