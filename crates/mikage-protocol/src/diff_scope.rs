use super::*;

#[derive(
  Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum DiffScope {
  #[default]
  Changes,
  Turn {
    run: RunId,
  },
  Uncommitted,
}
