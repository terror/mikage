use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Elapsed(pub(crate) u64);

impl Elapsed {
  pub(crate) fn ago(self) -> String {
    let Self(seconds) = self;

    match seconds {
      0..60 => "now".into(),
      60..3_600 => format!("{}m", seconds / 60),
      3_600..86_400 => format!("{}h", seconds / 3_600),
      _ => format!("{}d", seconds / 86_400),
    }
  }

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

  pub(crate) fn of(run: &Run, now: i64) -> Option<Self> {
    Some(Self::between(
      run.started?.into(),
      run.ended.map_or(now, i64::from),
    ))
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

  pub(crate) fn rough(self) -> String {
    let Self(seconds) = self;

    let (days, hours, minutes) =
      (seconds / 86_400, seconds / 3_600 % 24, seconds / 60 % 60);

    if days > 0 {
      format!("{days}d {hours}h")
    } else if hours > 0 {
      format!("{hours}h {minutes}m")
    } else if minutes > 0 {
      format!("{minutes}m")
    } else {
      "<1m".into()
    }
  }

  pub(crate) fn since(self) -> String {
    match self.0 {
      0..60 => "just now".into(),
      _ => format!("{} ago", self.ago()),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn ago() {
    #[track_caller]
    fn case(seconds: u64, expected: &str) {
      assert_eq!(Elapsed(seconds).ago(), expected);
    }

    case(59, "now");
    case(60, "1m");
    case(3_599, "59m");
    case(7_200, "2h");
    case(172_800, "2d");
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

  #[test]
  fn since() {
    #[track_caller]
    fn case(start: i64, end: i64, expected: &str) {
      assert_eq!(Elapsed::between(start, end).since(), expected);
    }

    case(1_000, 60_999, "just now");
    case(1_000, 61_000, "1m ago");
    case(61_000, 1_000, "just now");
  }
}
