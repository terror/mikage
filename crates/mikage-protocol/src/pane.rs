use super::*;

#[derive(Clone, Copy, Debug, Eq, IntoStaticStr, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum Pane {
  General,
  Providers,
  Threads,
  Tools,
  Worktrees,
}
