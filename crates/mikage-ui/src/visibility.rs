use super::*;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Visibility {
  Hidden,
  Shown,
}

impl Visibility {
  pub(crate) fn toggle(self) -> Self {
    match self {
      Self::Hidden => Self::Shown,
      Self::Shown => Self::Hidden,
    }
  }
}
