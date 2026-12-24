use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, VariantNames)]
#[serde(rename_all = "kebab-case", tag = "type")]
#[strum(serialize_all = "kebab-case")]
pub enum Schedule {
  Cron { expression: Cron },
  Interval { minutes: NonZeroU32 },
  Once { at: Timestamp },
}

impl Schedule {
  const GRACE: Duration = Duration::from_mins(10);

  pub fn advance<Tz: TimeZone>(
    &self,
    due: Timestamp,
    now: Timestamp,
    zone: &Tz,
  ) -> Option<Timestamp> {
    match self {
      Self::Interval { minutes } => {
        let period = Self::period(*minutes);

        let late = now.saturating_duration_since(due);

        let periods = u32::try_from(late.as_millis() / period.as_millis())
          .unwrap_or(u32::MAX)
          .saturating_add(1);

        Some(due + period.saturating_mul(periods))
      }
      Self::Cron { .. } | Self::Once { .. } => self.next(now, zone),
    }
  }

  pub fn missed<Tz: TimeZone>(&self, now: Timestamp, zone: &Tz) -> bool {
    match self {
      Self::Cron { expression } => expression
        .next(now - (Self::GRACE + Duration::from_millis(1)), zone)
        .is_none_or(|slot| slot > now),
      Self::Interval { .. } | Self::Once { .. } => false,
    }
  }

  pub fn next<Tz: TimeZone>(
    &self,
    after: Timestamp,
    zone: &Tz,
  ) -> Option<Timestamp> {
    match self {
      Self::Cron { expression } => expression.next(after, zone),
      Self::Interval { minutes } => Some(after + Self::period(*minutes)),
      Self::Once { at } => (*at > after).then_some(*at),
    }
  }

  fn period(minutes: NonZeroU32) -> Duration {
    Duration::from_mins(minutes.get().into())
  }
}

impl Display for Schedule {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self {
      Self::Cron { expression } => write!(f, "cron {expression}"),
      Self::Interval { minutes } if minutes.get() == 1 => {
        write!(f, "every minute")
      }
      Self::Interval { minutes } => write!(f, "every {minutes} minutes"),
      Self::Once { at } => write!(f, "once at {at}"),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn advance() {
    #[track_caller]
    fn case(schedule: &Schedule, due: &str, now: &str, expected: Option<&str>) {
      assert_eq!(
        schedule.advance(time(due), time(now), &Utc),
        expected.map(time),
      );
    }

    let hourly = interval(60);

    case(
      &hourly,
      "2026-01-01T09:00:00Z",
      "2026-01-01T09:00:00Z",
      Some("2026-01-01T10:00:00Z"),
    );
    case(
      &hourly,
      "2026-01-01T09:00:00Z",
      "2026-01-01T11:30:00Z",
      Some("2026-01-01T12:00:00Z"),
    );
    case(
      &cron("0 9 * * *"),
      "2026-01-01T09:00:00Z",
      "2026-01-01T09:01:00Z",
      Some("2026-01-02T09:00:00Z"),
    );
    case(
      &Schedule::Once {
        at: time("2026-01-01T09:00:00Z"),
      },
      "2026-01-01T09:00:00Z",
      "2026-01-01T09:00:00Z",
      None,
    );
  }

  fn cron(expression: &str) -> Schedule {
    Schedule::Cron {
      expression: expression.parse().unwrap(),
    }
  }

  #[test]
  fn display() {
    #[track_caller]
    fn case(schedule: &Schedule, expected: &str) {
      assert_eq!(schedule.to_string(), expected);
    }

    case(&cron("0 9 * * *"), "cron 0 9 * * *");
    case(&interval(1), "every minute");
    case(&interval(30), "every 30 minutes");
    case(
      &Schedule::Once {
        at: time("2026-01-01T09:00:00Z"),
      },
      "once at 2026-01-01T09:00:00Z",
    );
  }

  fn interval(minutes: u32) -> Schedule {
    Schedule::Interval {
      minutes: NonZeroU32::new(minutes).unwrap(),
    }
  }

  fn time(s: &str) -> Timestamp {
    s.parse().unwrap()
  }

  #[test]
  fn missed() {
    #[track_caller]
    fn case(schedule: &Schedule, now: &str, expected: bool) {
      assert_eq!(schedule.missed(time(now), &Utc), expected);
    }

    let daily = cron("0 9 * * *");

    case(&daily, "2026-01-01T09:00:00Z", false);
    case(&daily, "2026-01-01T09:10:00Z", false);
    case(&daily, "2026-01-01T09:10:01Z", true);
    case(&daily, "2026-01-02T09:05:00Z", false);
    case(&daily, "2026-01-02T08:00:00Z", true);
    case(&interval(1), "2026-01-02T09:00:00Z", false);
    case(
      &Schedule::Once {
        at: time("2026-01-01T09:00:00Z"),
      },
      "2026-01-02T09:00:00Z",
      false,
    );
  }

  #[test]
  fn next() {
    #[track_caller]
    fn case(schedule: &Schedule, after: &str, expected: Option<&str>) {
      assert_eq!(schedule.next(time(after), &Utc), expected.map(time));
    }

    case(
      &interval(30),
      "2026-01-01T09:00:00Z",
      Some("2026-01-01T09:30:00Z"),
    );

    let once = Schedule::Once {
      at: time("2026-01-01T09:00:00Z"),
    };

    case(&once, "2026-01-01T08:59:59Z", Some("2026-01-01T09:00:00Z"));
    case(&once, "2026-01-01T09:00:00Z", None);
    case(
      &cron("*/15 * * * *"),
      "2026-01-01T09:00:00Z",
      Some("2026-01-01T09:15:00Z"),
    );
  }
}
