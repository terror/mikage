use super::*;

#[derive(
  Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize,
)]
pub(crate) struct Favorite {
  pub(crate) harness: HarnessName,
  pub(crate) model: String,
}
