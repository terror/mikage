use super::*;

#[derive(
  Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize,
)]
pub struct Checks {
  pub failing: u64,
  pub passing: u64,
  pub pending: u64,
}

impl Checks {
  #[must_use]
  pub fn rollup(self) -> Option<(CheckState, u64)> {
    [
      (CheckState::Failing, self.failing),
      (CheckState::Pending, self.pending),
      (CheckState::Passing, self.passing),
    ]
    .into_iter()
    .find(|(_, count)| *count > 0)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn rollup() {
    #[track_caller]
    fn case(
      failing: u64,
      passing: u64,
      pending: u64,
      expected: Option<(CheckState, u64)>,
    ) {
      assert_eq!(
        Checks {
          failing,
          passing,
          pending,
        }
        .rollup(),
        expected,
      );
    }

    case(0, 0, 0, None);
    case(0, 3, 0, Some((CheckState::Passing, 3)));
    case(0, 3, 2, Some((CheckState::Pending, 2)));
    case(1, 3, 2, Some((CheckState::Failing, 1)));
  }
}
