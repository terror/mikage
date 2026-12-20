use super::*;

#[derive(
  Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(transparent)]
pub struct Timestamp(i64);

impl Timestamp {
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
}
