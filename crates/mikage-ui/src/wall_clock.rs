use super::*;

#[derive(Clone, Copy, Debug)]
pub(crate) struct WallClock {
  pub(crate) now: fn() -> i64,
  pub(crate) offset: fn(i64) -> i32,
}

impl WallClock {
  pub(crate) fn now(self) -> i64 {
    (self.now)()
  }
}

impl Default for WallClock {
  fn default() -> Self {
    Self {
      now: unix_ms,
      offset: |at| LocalTime::at(at).offset,
    }
  }
}
