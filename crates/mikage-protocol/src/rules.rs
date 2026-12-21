use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rules {
  pub inactive: Option<u64>,
  pub keep: Keep,
  pub merged: bool,
  pub unchanged: bool,
}

impl Rules {
  #[must_use]
  pub fn any(self) -> bool {
    self.inactive.is_some() || self.merged || self.unchanged
  }
}
