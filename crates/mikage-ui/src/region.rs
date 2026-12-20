use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Region {
  pub(crate) anchor: Point,
  pub(crate) head: Point,
}

impl Region {
  pub(crate) fn bounds(self) -> (Point, Point) {
    (self.anchor.min(self.head), self.anchor.max(self.head))
  }

  pub(crate) fn contains(self, point: Point) -> bool {
    let (start, end) = self.bounds();
    start <= point && point <= end
  }
}
