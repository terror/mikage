use super::*;

#[derive(
  Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize,
)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Scope {
  #[default]
  Changes,
  Latest,
  Tool {
    index: usize,
    run: RunId,
  },
  Turn {
    run: RunId,
  },
  Uncommitted,
}

impl Scope {
  pub(crate) fn remembered(self) -> bool {
    matches!(self, Self::Changes | Self::Latest | Self::Uncommitted)
  }
}
