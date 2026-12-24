use super::*;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum SendKey {
  CommandEnter,
  Enter,
}

impl SendKey {
  pub(crate) const ALL: [Self; 2] = all![Self::Enter, Self::CommandEnter];

  pub(crate) fn alternate(self) -> &'static str {
    match self {
      Self::CommandEnter => "⇧⌘Enter",
      Self::Enter => "⌘Enter",
    }
  }

  pub(crate) fn alternates(self, mods: Mods) -> bool {
    mods.cmd && !mods.alt && mods.shift == (self == Self::CommandEnter)
  }

  pub(crate) fn send(self) -> &'static str {
    match self {
      Self::CommandEnter => "⌘Enter",
      Self::Enter => "Enter",
    }
  }
}
