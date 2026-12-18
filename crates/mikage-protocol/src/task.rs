use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Task {
  pub repository: Utf8PathBuf,
  pub state: TaskState,
  pub title: String,
  pub worktree: Utf8PathBuf,
}
