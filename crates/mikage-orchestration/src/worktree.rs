use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Worktree {
  pub branch: String,
  pub path: Utf8PathBuf,
}
