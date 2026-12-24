use super::*;

#[derive(
  Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, VariantNames,
)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum PullRequestState {
  Closed,
  Draft,
  Merged,
  Open,
}

impl PullRequestState {
  #[must_use]
  pub fn open(self) -> bool {
    match self {
      Self::Closed | Self::Merged => false,
      Self::Draft | Self::Open => true,
    }
  }
}
