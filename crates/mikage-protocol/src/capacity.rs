use super::*;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Capacity {
  pub total: u64,
  pub used: u64,
}

impl Capacity {
  #[expect(clippy::cast_precision_loss)]
  #[must_use]
  pub fn percent(self) -> f64 {
    self.used as f64 / self.total.max(1) as f64 * 100.0
  }
}
