use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Timing {
  pub(crate) ended: Option<i64>,
  pub(crate) started: i64,
}

impl Timing {
  pub(crate) fn elapsed(self, now: i64) -> Elapsed {
    Elapsed::between(self.started, self.ended.unwrap_or(now))
  }
}
