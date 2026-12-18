use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Thread {
  pub project: ProjectId,
  pub state: ThreadState,
  pub title: String,
  pub worktree: Utf8PathBuf,
  pub worktree_state: WorktreeState,
}
