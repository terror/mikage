use super::*;

impl Terminal {
  pub(crate) fn link_at(&self, point: Point) -> Option<Hyperlink> {
    let cols = self.vt.size().cols;

    if let Some(target) = self.vt.uri(point.line, point.col) {
      let linked =
        |col: &u16| self.vt.uri(point.line, *col).as_ref() == Some(&target);

      let start = (0..point.col).rev().take_while(linked).last();

      let end = (point.col..cols).take_while(linked).last();

      return Some(Hyperlink {
        end: usize::from(end.unwrap_or(point.col)) + 1,
        start: usize::from(start.unwrap_or(point.col)),
        target,
      });
    }

    let mut text = String::new();

    let mut columns = Vec::new();

    for col in 0..cols {
      for c in self.contents(point.line, col, col).chars() {
        text.push(c);
        columns.push(usize::from(col));
      }
    }

    Hyperlink::detect(&text)
      .into_iter()
      .map(|link| Hyperlink {
        end: columns.get(link.end).copied().unwrap_or(usize::from(cols)),
        start: columns[link.start],
        target: link.target,
      })
      .find(|link| (link.start..link.end).contains(&usize::from(point.col)))
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn link_at() {
    #[track_caller]
    fn case(output: &str, col: u16, expected: Option<(usize, usize, &str)>) {
      let mut terminal = Terminal::canned(1, "");

      terminal.resize([300.0, 44.0], 7.2);

      terminal.feed(output);

      assert_eq!(
        terminal.link_at(point(0, col)),
        expected.map(|(start, end, target)| Hyperlink {
          end,
          start,
          target: target.into(),
        }),
      );
    }

    case(
      "foo https://bar.com baz",
      4,
      Some((4, 19, "https://bar.com")),
    );
    case(
      "foo https://bar.com baz",
      18,
      Some((4, 19, "https://bar.com")),
    );
    case("foo https://bar.com baz", 19, None);
    case("foo https://bar.com baz", 3, None);
    case("界 foo/bar.rs:3 baz", 3, Some((3, 15, "foo/bar.rs:3")));
    case("foo bar/baz", 6, Some((4, 11, "bar/baz")));
    case("foo\r\nbar/baz", 6, None);
    case(
      "\x1b]8;;https://foo.com\x1b\\bar\x1b]8;;\x1b\\ baz",
      1,
      Some((0, 3, "https://foo.com")),
    );
  }
}
