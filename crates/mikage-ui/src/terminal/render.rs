use super::*;

impl Terminal {
  fn color(ink: Option<Ink>, dark: bool) -> Option<Color> {
    match ink? {
      Ink::Indexed(index) => Some(Self::indexed(index, dark)),
      Ink::Rgb(r, g, b) => Some(Color::srgba_u8(r, g, b, 255)),
    }
  }

  fn indexed(index: u8, dark: bool) -> Color {
    if let Some(swatch) = theme::ansi::COLORS.get(usize::from(index)) {
      return swatch.resolve(dark);
    }

    if index >= 232 {
      let level = 8 + (index - 232) * 10;
      return Color::srgba_u8(level, level, level, 255);
    }

    let cube = index - 16;

    let level = |step: u8| if step == 0 { 0 } else { 55 + step * 40 };

    Color::srgba_u8(level(cube / 36), level(cube / 6 % 6), level(cube % 6), 255)
  }

  pub(crate) fn render(
    &self,
    theme: &Theme,
    focused: bool,
  ) -> (String, Vec<Span>) {
    let dark = theme.dark;

    let Grid { cols, rows } = self.vt.size();

    let top = self.top();

    let cursor = self.vt.cursor_visible().then(|| self.vt.cursor()).and_then(
      |(row, col)| {
        let row =
          u16::try_from(usize::from(row) + self.vt.scrollback()).ok()?;
        (row < rows).then_some((row, col))
      },
    );

    let cursor_color = theme::ansi::CURSOR.resolve(dark);

    let mut text = String::new();

    let mut spans = Vec::<Span>::new();

    for row in 0..rows {
      if row > 0 {
        text.push('\n');
      }

      let absolute = top + usize::from(row);

      let cells = (0..cols)
        .map(|col| self.vt.cell(absolute, col))
        .collect::<Vec<Option<Cell>>>();

      let used = cells
        .iter()
        .rposition(|cell| {
          cell.as_ref().is_some_and(|cell| {
            !cell.text.is_empty() || cell.bg.is_some() || cell.inverse
          })
        })
        .map_or(0, |col| col + 1);

      let end = match cursor {
        Some((cursor, col)) if cursor == row => used.max(usize::from(col) + 1),
        _ => used,
      };

      for (col, cell) in (0..cols).zip(&cells).take(end) {
        if cell.as_ref().is_some_and(|cell| cell.spacer) {
          continue;
        }

        let start = text.len();

        text.push_str(
          cell
            .as_ref()
            .filter(|cell| !cell.text.is_empty())
            .map_or(" ", |cell| cell.text.as_str()),
        );

        let span = Span::new(start, text.len());

        let span = match cell {
          Some(cell) => Self::style(span, cell, theme),
          None => span,
        };

        let point = Point {
          col,
          line: absolute,
        };

        let span = if self
          .selection
          .is_some_and(|selection| selection.contains(point))
        {
          span.bg(theme.palette.selection, 0.0)
        } else {
          span
        };

        let span = match &self.link {
          Some(link) if link.contains(point) => {
            span.color(theme.palette.link).underline(theme.palette.link)
          }
          _ => span,
        };

        let span = if cursor == Some((row, col)) {
          if focused {
            span.color(theme.palette.bg_page).bg(cursor_color, 0.0)
          } else {
            span.bg(cursor_color.alpha(0.35), 0.0)
          }
        } else {
          span
        };

        if span == Span::new(start, text.len()) {
          continue;
        }

        if let Some(last) = spans.last_mut()
          && last.end == span.start
          && Self::styled_alike(last, &span)
        {
          last.end = span.end;
          continue;
        }

        spans.push(span);
      }
    }

    (text, spans)
  }

  fn style(span: Span, cell: &Cell, theme: &Theme) -> Span {
    let p = theme.palette;

    let (fg, bg) = (
      Self::color(cell.fg, theme.dark),
      Self::color(cell.bg, theme.dark),
    );

    let (fg, bg) = if cell.inverse {
      (Some(bg.unwrap_or(p.bg_page)), Some(fg.unwrap_or(p.ink)))
    } else {
      (fg, bg)
    };

    let fg = if cell.dim {
      Some(fg.unwrap_or(p.ink).alpha(0.5))
    } else {
      fg
    };

    let span = match fg {
      Some(fg) => span.color(fg),
      None => span,
    };

    let span = match bg {
      Some(bg) => span.bg(bg, 0.0),
      None => span,
    };

    let span = if cell.bold { span.bold() } else { span };

    let span = if cell.italic { span.italic() } else { span };

    if cell.underline {
      span.underline(fg.unwrap_or(p.ink))
    } else {
      span
    }
  }

  fn styled_alike(a: &Span, b: &Span) -> bool {
    let plain = |span: &Span| Span {
      end: 0,
      start: 0,
      ..span.clone()
    };

    plain(a) == plain(b)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn indexed() {
    #[track_caller]
    fn case(index: u8, dark: bool, expected: u32) {
      assert_eq!(Terminal::indexed(index, dark), Color::srgba(expected));
    }

    case(1, true, 0xcd31_31ff);
    case(2, false, 0x107c_10ff);
    case(16, true, 0x0000_00ff);
    case(196, true, 0xff00_00ff);
    case(244, true, 0x8080_80ff);
  }

  #[test]
  fn render() {
    #[track_caller]
    fn case(output: &str, focused: bool, expected: (&str, Vec<Span>)) {
      let (text, spans) = expected;

      assert_eq!(
        terminal(output).render(&Theme::new(true, false), focused),
        (text.to_owned(), spans),
      );
    }

    let theme = Theme::new(true, false);

    let cursor = theme::ansi::CURSOR.resolve(true);

    case(
      "foo\r\n\x1b[1;31mbar\x1b[0m baz\x1b[?25l",
      false,
      (
        "foo\nbar baz",
        vec![Span::new(4, 7).color(Color::srgba(0xcd31_31ff)).bold()],
      ),
    );

    case(
      "\x1b[7mfoo",
      false,
      (
        "foo \n",
        vec![
          Span::new(0, 3)
            .color(theme.palette.bg_page)
            .bg(theme.palette.ink, 0.0),
          Span::new(3, 4).bg(cursor.alpha(0.35), 0.0),
        ],
      ),
    );

    case(
      "foo",
      true,
      (
        "foo \n",
        vec![Span::new(3, 4).color(theme.palette.bg_page).bg(cursor, 0.0)],
      ),
    );

    let mut terminal = terminal("baz\r\nfoo bar");

    terminal.selection = Some(region((1, 4), (1, 5)));

    terminal.link = Some(TerminalLink {
      hyperlink: Hyperlink {
        end: 3,
        start: 1,
        target: "foo".into(),
      },
      line: 1,
    });

    assert_eq!(
      terminal.render(&theme, false),
      (
        "baz\nfoo bar ".into(),
        vec![
          Span::new(5, 7)
            .color(theme.palette.link)
            .underline(theme.palette.link),
          Span::new(8, 10).bg(theme.palette.selection, 0.0),
          Span::new(11, 12).bg(cursor.alpha(0.35), 0.0),
        ],
      ),
    );
  }
}
