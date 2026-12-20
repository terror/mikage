use super::*;

#[derive(
  Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(transparent)]
pub struct Timestamp(i64);

impl Timestamp {
  pub const INDEFINITE: Self = Self(253_402_300_799_000);

  pub fn at<Tz: TimeZone>(self, zone: &Tz) -> Option<DateTime<Tz>> {
    zone.timestamp_millis_opt(self.0).single()
  }

  #[must_use]
  pub fn now() -> Self {
    Self(
      SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|duration| i64::try_from(duration.as_millis()).ok())
        .unwrap_or_default(),
    )
  }

  #[must_use]
  pub fn saturating_duration_since(self, earlier: Self) -> Duration {
    Duration::from_millis(
      u64::try_from(self.0.saturating_sub(earlier.0)).unwrap_or_default(),
    )
  }
}

impl Add<Duration> for Timestamp {
  type Output = Self;

  fn add(self, duration: Duration) -> Self {
    Self(
      self.0.saturating_add(
        i64::try_from(duration.as_millis()).unwrap_or(i64::MAX),
      ),
    )
  }
}

impl<Tz: TimeZone> From<DateTime<Tz>> for Timestamp {
  fn from(datetime: DateTime<Tz>) -> Self {
    Self(datetime.timestamp_millis())
  }
}

impl Display for Timestamp {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    match self.at(&Utc) {
      Some(datetime) => write!(
        f,
        "{}",
        datetime.to_rfc3339_opts(SecondsFormat::AutoSi, true),
      ),
      None => write!(f, "{}", self.0),
    }
  }
}

impl From<i64> for Timestamp {
  fn from(milliseconds: i64) -> Self {
    Self(milliseconds)
  }
}

impl From<Timestamp> for i64 {
  fn from(timestamp: Timestamp) -> Self {
    timestamp.0
  }
}

impl FromStr for Timestamp {
  type Err = TimestampError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    DateTime::parse_from_rfc3339(s)
      .map(Self::from)
      .context(timestamp_error::Invalid { timestamp: s })
  }
}

impl Sub<Duration> for Timestamp {
  type Output = Self;

  fn sub(self, duration: Duration) -> Self {
    Self(
      self.0.saturating_sub(
        i64::try_from(duration.as_millis()).unwrap_or(i64::MAX),
      ),
    )
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn add() {
    #[track_caller]
    fn case(timestamp: i64, milliseconds: u64, expected: i64) {
      assert_eq!(
        Timestamp::from(timestamp) + Duration::from_millis(milliseconds),
        Timestamp::from(expected),
      );
    }

    case(1, 2, 3);
    case(i64::MAX - 1, 2, i64::MAX);
    case(1, u64::MAX, i64::MAX);
  }

  #[test]
  fn from_str() {
    #[track_caller]
    fn case(s: &str, expected: Result<&str, &str>) {
      assert_eq!(
        s.parse::<Timestamp>()
          .map(|timestamp| timestamp.to_string())
          .map_err(|error| error.to_string()),
        expected.map(str::to_owned).map_err(str::to_owned),
      );
    }

    case("2026-01-01T09:00:00+01:00", Ok("2026-01-01T08:00:00Z"));
    case("2026-01-01T09:00:00.5Z", Ok("2026-01-01T09:00:00.500Z"));
    case(
      "2026-01-01 09:00",
      Err("invalid timestamp `2026-01-01 09:00`: premature end of input"),
    );
  }

  #[test]
  fn saturating_duration_since() {
    assert_eq!(
      Timestamp::from(3).saturating_duration_since(Timestamp::from(1)),
      Duration::from_millis(2),
    );

    assert_eq!(
      Timestamp::from(1).saturating_duration_since(Timestamp::from(3)),
      Duration::ZERO,
    );
  }
}
