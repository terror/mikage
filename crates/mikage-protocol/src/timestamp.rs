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
