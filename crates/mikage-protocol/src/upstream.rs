use super::*;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Upstream {
  pub ahead: u64,
  pub behind: u64,
}

impl Upstream {
  #[must_use]
  pub fn diverged(self) -> bool {
    self.ahead > 0 && self.behind > 0
  }
}
