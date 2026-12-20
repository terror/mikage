use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TerminalLink {
  pub(crate) hyperlink: Hyperlink,
  pub(crate) line: usize,
}

impl TerminalLink {
  pub(crate) fn contains(&self, point: Point) -> bool {
    self.line == point.line
      && (self.hyperlink.start..self.hyperlink.end)
        .contains(&usize::from(point.col))
  }
}
