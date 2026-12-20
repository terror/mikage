use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Skew {
  Newer,
  Older,
}

impl Skew {
  #[must_use]
  pub fn new(expected: &str, actual: &str) -> Option<Self> {
    match (actual.len(), actual).cmp(&(expected.len(), expected)) {
      Ordering::Equal => None,
      Ordering::Greater => Some(Self::Newer),
      Ordering::Less => Some(Self::Older),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    #[track_caller]
    fn case(expected: &str, actual: &str, skew: Option<Skew>) {
      assert_eq!(Skew::new(expected, actual), skew);
    }

    case("1", "1", None);
    case("1", "2", Some(Skew::Newer));
    case("10", "9", Some(Skew::Older));
  }
}
