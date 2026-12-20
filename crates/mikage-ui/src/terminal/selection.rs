use super::*;

impl Terminal {
  pub(super) fn contents(&self, line: usize, first: u16, last: u16) -> String {
    (first..=last)
      .filter_map(|col| self.vt.cell(line, col))
      .filter(|cell| !cell.spacer)
      .map(|cell| {
        if cell.text.is_empty() {
          " ".into()
        } else {
          cell.text
        }
      })
      .collect()
  }

  pub(crate) fn extend(&mut self, point: Point) {
    if let Some(anchor) = self.press
      && anchor != point
    {
      self.selection = Some(Region {
        anchor,
        head: point,
      });
    }
  }

  pub(crate) fn point(&self, x: f32, y: f32, cell: f32) -> Point {
    let Grid { cols, rows } = self.vt.size();

    let index = |offset: f32, size: f32, count: u16| {
      let index = ((offset - Self::PADDING) / size)
        .floor()
        .clamp(0.0, f32::from(count - 1));

      #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
      let index = index as u16;

      index
    };

    Point {
      col: index(x, cell, cols),
      line: self.top() + usize::from(index(y, Self::CELL_HEIGHT, rows)),
    }
  }

  pub(crate) fn press(&mut self, point: Point, clicks: u32) {
    self.press = (clicks <= 1).then_some(point);

    self.selection = match clicks {
      2 => self.word(point),
      3.. => Some(Region {
        anchor: Point {
          col: 0,
          line: point.line,
        },
        head: Point {
          col: self.vt.size().cols - 1,
          line: point.line,
        },
      }),
      _ => None,
    };
  }

  pub(crate) fn release(&mut self) -> bool {
    self.press.take().is_some() && self.selection.is_none()
  }

  pub(crate) fn selected(&self) -> Option<String> {
    let (start, end) = self.selection?.bounds();

    let last = self.vt.size().cols - 1;

    let start = start.max(Point {
      col: 0,
      line: self.vt.first(),
    });

    let end = end.min(Point {
      col: last,
      line: self.vt.lines() - 1,
    });

    let mut text = String::new();

    for line in start.line..=end.line {
      let cells = self.contents(
        line,
        if line == start.line { start.col } else { 0 },
        if line == end.line { end.col } else { last },
      );

      if line != end.line && self.vt.wrapped(line) {
        text.push_str(&cells);
      } else {
        text.push_str(cells.trim_end());

        if line != end.line {
          text.push('\n');
        }
      }
    }

    Some(text)
  }

  fn word(&self, point: Point) -> Option<Region> {
    let cols = self.vt.size().cols;

    let word = |col: u16| {
      self
        .contents(point.line, col, col)
        .chars()
        .next()
        .is_some_and(|c| !Hyperlink::separator(c))
    };

    let spacer = |col: u16| {
      self
        .vt
        .cell(point.line, col)
        .is_some_and(|cell| cell.spacer)
    };

    let point = if spacer(point.col) {
      Point {
        col: point.col - 1,
        line: point.line,
      }
    } else {
      point
    };

    if !word(point.col) {
      return None;
    }

    let start = (0..point.col)
      .rev()
      .take_while(|col| word(*col) || spacer(*col))
      .last()
      .unwrap_or(point.col);

    let end = (point.col..cols)
      .take_while(|col| word(*col) || spacer(*col))
      .last()
      .unwrap_or(point.col);

    Some(Region {
      anchor: Point {
        col: start,
        line: point.line,
      },
      head: Point {
        col: end,
        line: point.line,
      },
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn point_at() {
    #[track_caller]
    fn case(x: f32, y: f32, expected: (usize, u16)) {
      assert_eq!(
        terminal("foo\r\nbar\r\nbaz").point(x, y, 7.2),
        point(expected.0, expected.1),
      );
    }

    case(4.0, 4.0, (1, 0));
    case(4.0 + 7.2 * 2.5, 4.0 + 18.5, (2, 2));
    case(-10.0, -10.0, (1, 0));
    case(1000.0, 1000.0, (2, 9));

    let mut terminal = terminal("foo\r\nbar\r\nbaz");

    terminal.scrolled(Terminal::CELL_HEIGHT);

    assert_eq!(terminal.point(4.0, 4.0, 7.2), point(0, 0));
  }

  #[test]
  fn select() {
    #[track_caller]
    fn case(terminal: &mut Terminal, expected: Option<&str>) {
      assert_eq!(terminal.selected().as_deref(), expected);
    }

    let mut terminal = terminal("foo bar\r\nbaz");

    let at = terminal.point(4.0 + 7.2 * 5.5, 4.0, 7.2);

    terminal.press(at, 2);

    case(&mut terminal, Some("bar"));

    terminal.press(at, 3);

    case(&mut terminal, Some("foo bar"));

    terminal.press(point(0, 3), 2);

    case(&mut terminal, None);

    terminal.press(at, 1);

    terminal.extend(at);

    assert!(terminal.release());

    case(&mut terminal, None);

    terminal.press(point(0, 1), 1);

    terminal.extend(point(1, 1));

    assert!(!terminal.release());

    case(&mut terminal, Some("oo bar\nba"));

    terminal.extend(point(1, 2));

    case(&mut terminal, Some("oo bar\nba"));

    let mut wide = self::terminal("界界 foo");

    wide.press(point(0, 3), 2);

    case(&mut wide, Some("界界"));
  }

  #[test]
  fn selected() {
    #[track_caller]
    fn case(
      output: &str,
      anchor: (usize, u16),
      head: (usize, u16),
      expected: &str,
    ) {
      let mut terminal = terminal(output);

      terminal.scrolled(Terminal::CELL_HEIGHT);

      terminal.selection = Some(region(anchor, head));

      assert_eq!(
        (terminal.selected().as_deref(), terminal.vt.scrollback(),),
        (Some(expected), 1),
      );
    }

    case("foo bar\r\nbaz\r\nqux", (0, 4), (1, 1), "bar\nba");
    case("foo bar\r\nbaz\r\nqux", (2, 9), (0, 0), "foo bar\nbaz\nqux");
    case("foo\r\n0123456789abc", (1, 2), (2, 1), "23456789ab");
    case("foo\r\nbar\r\nbaz\r\nqux", (2, 0), (2, 9), "baz");
    case("foo\r\nbar\r\nbaz\r\nqux", (3, 0), (3, 9), "qux");
    case("foo\r\nbar\r\nbaz", (0, 0), (5, 0), "foo\nbar\nbaz");

    let output = (0..1002)
      .map(|n| n.to_string())
      .collect::<Vec<String>>()
      .join("\r\n");

    let mut terminal = terminal(&output);

    terminal.selection = Some(region((1001, 0), (1001, 9)));

    terminal.feed("\r\nfoo");

    terminal.scrolled(Terminal::CELL_HEIGHT * 10.0);

    assert_eq!(terminal.selected().as_deref(), Some("1001"));

    terminal.selection = Some(region((500, 0), (500, 9)));

    assert_eq!(terminal.selected().as_deref(), Some("500"));
  }
}
