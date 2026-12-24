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
  fn boundaries() {
    #[track_caller]
    fn case(seconds: i64, ago: &str, clock: &str, since: &str) {
      let elapsed = Elapsed::between(0, seconds * 1000);

      assert_eq!(
        (elapsed.ago(), elapsed.clock(), elapsed.since()),
        (ago.into(), clock.into(), since.into()),
      );
    }

    case(-1, "now", "0:00", "just now");
    case(59, "now", "0:59", "just now");
    case(60, "1m", "1:00", "1m ago");
    case(3_600, "1h", "1:00:00", "1h ago");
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
