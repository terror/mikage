use super::*;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum UpdateCheck {
  Daily,
  Manual,
}

impl UpdateCheck {
  pub(crate) fn toggle(self) -> Self {
    match self {
      Self::Daily => Self::Manual,
      Self::Manual => Self::Daily,
    }
  }
}
