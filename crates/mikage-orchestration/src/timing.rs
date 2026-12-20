use super::*;

#[derive(Clone, Copy, Debug)]
pub struct Timing {
  pub backoff: Duration,
  pub flush: Duration,
  pub poll: Duration,
  pub reprobe: Option<Duration>,
}

impl Timing {
  pub(crate) const ATTEMPTS: u32 = 5;

  pub(crate) fn backoff(self, attempts: u32) -> Option<Duration> {
    (attempts + 1 < Self::ATTEMPTS).then(|| self.backoff * (1 << attempts))
  }
}

impl Default for Timing {
  fn default() -> Self {
    Self {
      backoff: Duration::from_millis(100),
      flush: Duration::from_secs(2),
      poll: Duration::from_secs(1),
      reprobe: Some(Duration::from_mins(5)),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn backoff() {
    #[track_caller]
    fn case(attempts: u32, expected: Option<u64>) {
      assert_eq!(
        Timing::default().backoff(attempts),
        expected.map(Duration::from_millis),
      );
    }

    case(0, Some(100));
    case(1, Some(200));
    case(3, Some(800));
    case(4, None);
  }
}
