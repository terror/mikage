#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Elapsed(pub(crate) u64);

impl Elapsed {
  pub(crate) fn between(start: i64, end: i64) -> Self {
    Self(u64::try_from((end - start).max(0) / 1000).unwrap_or_default())
  }

  pub(crate) fn clock(self) -> String {
    let Self(seconds) = self;

    let (hours, minutes, seconds) =
      (seconds / 3600, seconds / 60 % 60, seconds % 60);

    if hours > 0 {
      format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
      format!("{minutes}:{seconds:02}")
    }
  }

  pub(crate) fn prose(self) -> String {
    let Self(seconds) = self;

    let (hours, minutes, seconds) =
      (seconds / 3600, seconds / 60 % 60, seconds % 60);

    if hours > 0 {
      format!("{hours}h {minutes:02}m")
    } else if minutes > 0 {
      format!("{minutes}m {seconds:02}s")
    } else {
      format!("{seconds}s")
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn between() {
    assert_eq!(Elapsed::between(1_000, 42_999), Elapsed(41));
    assert_eq!(Elapsed::between(2_000, 1_000), Elapsed(0));
  }

  #[test]
  fn clock() {
    #[track_caller]
    fn case(seconds: u64, expected: &str) {
      assert_eq!(Elapsed(seconds).clock(), expected);
    }

    case(0, "0:00");
    case(41, "0:41");
    case(727, "12:07");
    case(3753, "1:02:33");
  }

  #[test]
  fn prose() {
    #[track_caller]
    fn case(seconds: u64, expected: &str) {
      assert_eq!(Elapsed(seconds).prose(), expected);
    }

    case(12, "12s");
    case(64, "1m 04s");
    case(3720, "1h 02m");
  }
}
