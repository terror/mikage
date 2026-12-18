use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Thread {
  pub repository: Utf8PathBuf,
  pub state: ThreadState,
  pub title: String,
  pub worktree: Utf8PathBuf,
}
