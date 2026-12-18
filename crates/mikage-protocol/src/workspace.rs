use super::*;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Workspace {
  #[default]
  Shared,
  Worktree,
}
