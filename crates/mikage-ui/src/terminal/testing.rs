use super::*;

pub(crate) fn point(line: usize, col: u16) -> Point {
  Point { col, line }
}

pub(crate) fn region(anchor: (usize, u16), head: (usize, u16)) -> Region {
  Region {
    anchor: point(anchor.0, anchor.1),
    head: point(head.0, head.1),
  }
}

pub(crate) fn terminal(output: &str) -> Terminal {
  let mut terminal = Terminal::canned(1, "");

  terminal.resize([80.0, 44.0], 7.2);

  terminal.feed(output);

  terminal
}
