use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Point {
  pub(crate) col: u16,
  pub(crate) line: usize,
}

impl Ord for Point {
  fn cmp(&self, other: &Self) -> Ordering {
    (self.line, self.col).cmp(&(other.line, other.col))
  }
}

impl PartialOrd for Point {
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    Some(self.cmp(other))
  }
}
