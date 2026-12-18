use super::*;

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Workspace {
  #[default]
  Shared,
  Worktree,
}

impl From<Workspace> for mikage_protocol::Workspace {
  fn from(workspace: Workspace) -> Self {
    match workspace {
      Workspace::Shared => Self::Shared,
      Workspace::Worktree => Self::Worktree,
    }
  }
}
