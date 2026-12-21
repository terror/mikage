use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Limit {
  pub(crate) left: Option<f64>,
  pub(crate) resets: Option<u64>,
  pub(crate) window: Option<f64>,
}

impl Limit {
  pub(crate) fn ahead(self) -> bool {
    matches!((self.left, self.window), (Some(left), Some(window)) if left < window)
  }

  pub(crate) fn new(meter: &QuotaMeter, now: i64) -> Self {
    let resets = meter.resets.map(|resets| {
      u64::try_from((i64::from(resets) - now).max(0) / 1000).unwrap_or_default()
    });

    #[expect(clippy::cast_precision_loss)]
    let window = resets.zip(meter.window.filter(|window| *window > 0)).map(
      |(resets, window)| {
        (resets as f64 / window as f64 * 100.0).clamp(0.0, 100.0)
      },
    );

    Self {
      left: meter.used.map(|used| (100.0 - used).clamp(0.0, 100.0)),
      resets,
      window,
    }
  }

  pub(crate) fn resets_in(self) -> Option<String> {
    let seconds = self.resets?;

    let (days, hours, minutes) =
      (seconds / 86_400, seconds / 3_600 % 24, seconds / 60 % 60);

    Some(if days > 0 {
      format!("{days}d {hours}h")
    } else if hours > 0 {
      format!("{hours}h {minutes}m")
    } else if minutes > 0 {
      format!("{minutes}m")
    } else {
      "<1m".into()
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    #[track_caller]
    fn case(
      used: Option<f64>,
      resets: Option<i64>,
      window: Option<u64>,
      expected: (Option<f64>, Option<f64>, Option<&str>, bool),
    ) {
      let limit = Limit::new(
        &QuotaMeter {
          id: "foo".into(),
          label: None,
          remaining: None,
          resets: resets.map(Timestamp::from),
          unit: None,
          used,
          window,
        },
        1_000_000,
      );

      assert_eq!(
        (
          limit.left,
          limit.window,
          limit.resets_in().as_deref(),
          limit.ahead(),
        ),
        expected,
      );
    }

    case(None, None, None, (None, None, None, false));
    case(Some(150.0), None, None, (Some(0.0), None, None, false));
    case(
      Some(25.0),
      Some(1_000_000 + 3_600_000),
      Some(14_400),
      (Some(75.0), Some(25.0), Some("1h 0m"), false),
    );
    case(
      Some(80.0),
      Some(1_000_000 + 7_200_000),
      Some(14_400),
      (Some(20.0), Some(50.0), Some("2h 0m"), true),
    );
    case(
      Some(0.0),
      Some(1_000_000 + 90_061_000),
      Some(0),
      (Some(100.0), None, Some("1d 1h"), false),
    );
    case(
      Some(0.0),
      Some(1_000_000 + 120_000),
      None,
      (Some(100.0), None, Some("2m"), false),
    );
    case(
      Some(0.0),
      Some(0),
      Some(60),
      (Some(100.0), Some(0.0), Some("<1m"), false),
    );
  }
}
