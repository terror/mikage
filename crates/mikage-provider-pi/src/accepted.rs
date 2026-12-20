use super::*;

#[derive(Debug, Deserialize)]
pub(crate) struct Accepted {
  #[serde(default)]
  pub(crate) disposition: Disposition,
}
