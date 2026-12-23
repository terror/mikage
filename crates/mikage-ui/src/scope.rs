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

impl From<DiffScope> for Scope {
  fn from(scope: DiffScope) -> Self {
    match scope {
      DiffScope::Changes => Self::Changes,
      DiffScope::Turn { run } => Self::Turn { run },
      DiffScope::Uncommitted => Self::Uncommitted,
    }
  }
}
