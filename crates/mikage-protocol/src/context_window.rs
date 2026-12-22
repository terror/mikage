use super::*;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ContextWindow {
  pub size: u64,
  pub used: u64,
}

impl ContextWindow {
  #[must_use]
  pub fn percent(self) -> Option<u64> {
    self.used.saturating_mul(100).checked_div(self.size)
  }
}
