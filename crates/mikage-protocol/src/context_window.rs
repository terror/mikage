use super::*;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ContextWindow {
  pub size: u64,
  pub used: u64,
}
