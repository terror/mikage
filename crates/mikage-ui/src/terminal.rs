use super::*;

pub(crate) struct Terminal {
  area: Option<[f32; 2]>,
  pub(crate) id: u32,
  pub(crate) link: Option<(usize, Hyperlink)>,
  parser: vt100::Parser<Tally>,
  press: Option<Point>,
  #[cfg(not(target_arch = "wasm32"))]
  pty: Option<Pty>,
  pub(crate) selection: Option<Region>,
  pub(crate) unseen: bool,
  wheel: f32,
}

impl Terminal {
  const ANSI_DARK: [u32; 16] = [
    0x0000_00ff,
    0xcd31_31ff,
    0x0dbc_79ff,
    0xe5e5_10ff,
    0x2472_c8ff,
    0xbc3f_bcff,
    0x11a8_cdff,
    0xe5e5_e5ff,
    0x6666_66ff,
    0xf14c_4cff,
    0x23d1_8bff,
    0xf5f5_43ff,
    0x3b8e_eaff,
    0xd670_d6ff,
    0x29b8_dbff,
    0xe5e5_e5ff,
  ];

  const ANSI_LIGHT: [u32; 16] = [
    0x0000_00ff,
    0xcd31_31ff,
    0x107c_10ff,
    0x9498_00ff,
    0x0451_a5ff,
    0xbc05_bcff,
    0x0598_bcff,
    0x5555_55ff,
    0x6666_66ff,
    0xcd31_31ff,
    0x14ce_14ff,
    0xb5ba_00ff,
    0x0451_a5ff,
    0xbc05_bcff,
    0x0598_bcff,
    0xa5a5_a5ff,
  ];

  pub(crate) const CELL_HEIGHT: f32 = 18.0;

  pub(crate) const CELL_WIDTH: f32 = 7.2;

  const CURSOR_DARK: u32 = 0xb4cb_ffff;

  const CURSOR_LIGHT: u32 = 0x2638_4eff;

  pub(crate) const PADDING: f32 = 4.0;

  const SCROLLBACK: usize = 1000;

  pub(crate) fn bottom(&mut self) {
    self.parser.screen_mut().set_scrollback(0);
    self.unseen = false;
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn busy(&self) -> bool {
    self.pty.as_ref().is_some_and(Pty::busy)
  }

  #[cfg(target_arch = "wasm32")]
  #[expect(clippy::unused_self)]
  pub(crate) fn busy(&self) -> bool {
    false
  }

  pub(crate) fn canned(id: u32, output: &str) -> Self {
    let mut terminal = Self::new(id);

    terminal.feed(output);

    terminal
  }

  fn cells(length: f32, cell: f32) -> u16 {
    let count = ((length - 2.0 * Self::PADDING) / cell)
      .floor()
      .clamp(1.0, f32::from(u16::MAX));

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let count = count as u16;

    count
  }

  pub(crate) fn clear(&mut self) {
    self.selection = None;

    self.link = None;

    self.bottom();

    let screen = self.parser.screen();

    if screen.alternate_screen() {
      return;
    }

    let (row, _) = screen.cursor_position();

    let scroll = if row > 0 {
      format!("\x1b[{row}S\x1b[{row}A")
    } else {
      String::new()
    };

    self.process(format!("{scroll}\x1b[3J").as_bytes());
  }

  fn color(color: vt100::Color, dark: bool) -> Option<Color> {
    match color {
      vt100::Color::Default => None,
      vt100::Color::Idx(index) => Some(Self::indexed(index, dark)),
      vt100::Color::Rgb(r, g, b) => Some(Color::srgba_u8(r, g, b, 255)),
    }
  }

  fn contents(
    screen: &vt100::Screen,
    row: u16,
    first: u16,
    last: u16,
  ) -> String {
    (first..=last)
      .filter_map(|col| screen.cell(row, col))
      .filter(|cell| !cell.is_wide_continuation())
      .map(|cell| {
        if cell.has_contents() {
          cell.contents()
        } else {
          " "
        }
      })
      .collect()
  }

  fn control(c: char) -> Option<u8> {
    match c.to_ascii_lowercase() {
      c if c.is_ascii_control() => u8::try_from(c).ok(),
      ' ' | '2' | '@' => Some(0),
      c @ 'a'..='z' => Some(u8::try_from(c).ok()? - b'a' + 1),
      '[' | '3' => Some(0x1b),
      '\\' | '4' => Some(0x1c),
      ']' | '5' => Some(0x1d),
      '^' | '6' => Some(0x1e),
      '-' | '_' | '7' => Some(0x1f),
      '8' | '?' => Some(0x7f),
      _ => None,
    }
  }

  fn encode(&self, event: &KeyEvent) -> Option<Vec<u8>> {
    let mods = event.mods;

    let arrow = |code: char| {
      if mods.alt && code == 'C' {
        return b"\x1bf".to_vec();
      }

      if mods.alt && code == 'D' {
        return b"\x1bb".to_vec();
      }

      let prefix = if self.parser.screen().application_cursor() {
        "\x1bO"
      } else {
        "\x1b["
      };

      format!("{prefix}{code}").into_bytes()
    };

    let bytes = match &event.key {
      Key::Backspace if mods.alt => b"\x1b\x7f".to_vec(),
      Key::Backspace => b"\x7f".to_vec(),
      Key::Command(c) if mods.ctrl => vec![Self::control(*c)?],
      Key::Delete => b"\x1b[3~".to_vec(),
      Key::Down => arrow('B'),
      Key::End => b"\x1b[F".to_vec(),
      Key::Enter => b"\r".to_vec(),
      Key::Escape => b"\x1b".to_vec(),
      Key::Function(number @ 1..=4) => {
        vec![0x1b, b'O', b'P' + number - 1]
      }
      Key::Function(number @ 5..=12) => {
        let code = [15, 17, 18, 19, 20, 21, 23, 24][usize::from(number - 5)];
        format!("\x1b[{code}~").into_bytes()
      }
      Key::Home => b"\x1b[H".to_vec(),
      Key::Insert => b"\x1b[2~".to_vec(),
      Key::Left => arrow('D'),
      Key::PageDown => b"\x1b[6~".to_vec(),
      Key::PageUp => b"\x1b[5~".to_vec(),
      Key::Right => arrow('C'),
      Key::Tab if mods.shift => b"\x1b[Z".to_vec(),
      Key::Tab => b"\t".to_vec(),
      Key::Text(text) if mods.ctrl => {
        let mut chars = text.chars();

        let c = chars.next()?;

        if chars.next().is_some() {
          return None;
        }

        vec![Self::control(c)?]
      }
      Key::Text(text) => text.as_bytes().to_vec(),
      Key::Up => arrow('A'),
      _ => return None,
    };

    Some(bytes)
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn exited(&self) -> bool {
    self.pty.as_ref().is_some_and(Pty::exited)
  }

  #[cfg(target_arch = "wasm32")]
  #[expect(clippy::unused_self)]
  pub(crate) fn exited(&self) -> bool {
    false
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

  pub(crate) fn feed(&mut self, output: &str) {
    self.process(output.as_bytes());
  }

  fn indexed(index: u8, dark: bool) -> Color {
    let ansi = if dark {
      Self::ANSI_DARK
    } else {
      Self::ANSI_LIGHT
    };

    if let Some(rgba) = ansi.get(usize::from(index)) {
      return Color::srgba(*rgba);
    }

    if index >= 232 {
      let level = 8 + (index - 232) * 10;
      return Color::srgba_u8(level, level, level, 255);
    }

    let cube = index - 16;

    let level = |step: u8| if step == 0 { 0 } else { 55 + step * 40 };

    Color::srgba_u8(level(cube / 36), level(cube / 6 % 6), level(cube % 6), 255)
  }

  pub(crate) fn key(&mut self, event: &KeyEvent) -> bool {
    let Some(bytes) = self.encode(event) else {
      return false;
    };

    self.bottom();

    self.write(&bytes);

    true
  }

  pub(crate) fn link_at(&self, point: Point) -> Option<Hyperlink> {
    let row = u16::try_from(point.line.checked_sub(self.top())?).ok()?;

    let screen = self.parser.screen();

    let cols = screen.size().1.get();

    let mut text = String::new();

    let mut columns = Vec::new();

    for col in 0..cols {
      for c in Self::contents(screen, row, col, col).chars() {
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

  fn new(id: u32) -> Self {
    Self {
      area: None,
      id,
      link: None,
      parser: vt100::Parser::new_with_callbacks(
        vt100::Parser::DEFAULT_ROWS,
        vt100::Parser::DEFAULT_COLS,
        Self::SCROLLBACK,
        Tally::default(),
      ),
      press: None,
      #[cfg(not(target_arch = "wasm32"))]
      pty: None,
      selection: None,
      unseen: false,
      wheel: 0.0,
    }
  }

  pub(crate) fn paste(&mut self, text: &str) {
    let text = self.pasted(text);
    self.bottom();
    self.write(text.as_bytes());
  }

  fn pasted(&self, text: &str) -> String {
    let text = text.replace("\r\n", "\r").replace('\n', "\r");

    if self.parser.screen().bracketed_paste() {
      format!("\x1b[200~{text}\x1b[201~")
    } else {
      text
    }
  }

  pub(crate) fn point(&self, x: f32, y: f32, cell: f32) -> Point {
    let (rows, cols) = self.parser.screen().size();

    let index = |offset: f32, size: f32, count: u16| {
      let index = ((offset - Self::PADDING) / size)
        .floor()
        .clamp(0.0, f32::from(count - 1));

      #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
      let index = index as u16;

      index
    };

    Point {
      col: index(x, cell, cols.get()),
      line: self.top() + usize::from(index(y, Self::CELL_HEIGHT, rows.get())),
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
          col: self.parser.screen().size().1.get() - 1,
          line: point.line,
        },
      }),
      _ => None,
    };
  }

  fn process(&mut self, bytes: &[u8]) {
    self.parser.process(bytes);

    if self.parser.screen().scrollback() > 0 {
      self.unseen = true;
    }
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn pump(&mut self) -> bool {
    let Some(pty) = &mut self.pty else {
      return false;
    };

    let output = pty.read();

    if output.is_empty() {
      return false;
    }

    self.process(&output);

    true
  }

  #[cfg(target_arch = "wasm32")]
  #[expect(clippy::unused_self)]
  pub(crate) fn pump(&mut self) -> bool {
    false
  }

  pub(crate) fn refit(&mut self, cell: f32) -> bool {
    self.area.is_some_and(|area| self.resize(area, cell))
  }

  pub(crate) fn release(&mut self) -> bool {
    self.press.take().is_some() && self.selection.is_none()
  }

  pub(crate) fn render(
    &self,
    theme: &Theme,
    focused: bool,
  ) -> (String, Vec<Span>) {
    let dark = theme.dark;

    let screen = self.parser.screen();

    let (rows, cols) = screen.size();

    let top = self.top();

    let cursor = (!screen.hide_cursor())
      .then(|| screen.cursor_position())
      .and_then(|(row, col)| {
        let row = u16::try_from(usize::from(row) + screen.scrollback()).ok()?;
        (row < rows.get()).then_some((row, col))
      });

    let cursor_color = Color::srgba(if dark {
      Self::CURSOR_DARK
    } else {
      Self::CURSOR_LIGHT
    });

    let mut text = String::new();

    let mut spans = Vec::<Span>::new();

    for row in 0..rows.get() {
      if row > 0 {
        text.push('\n');
      }

      let used = (0..cols.get())
        .rev()
        .find(|col| {
          screen.cell(row, *col).is_some_and(|cell| {
            cell.has_contents()
              || cell.bgcolor() != vt100::Color::Default
              || cell.inverse()
          })
        })
        .map_or(0, |col| col + 1);

      let end = match cursor {
        Some((line, col)) if line == row => used.max(col + 1),
        _ => used,
      };

      for col in 0..end {
        let cell = screen.cell(row, col);

        if cell.is_some_and(vt100::Cell::is_wide_continuation) {
          continue;
        }

        let start = text.len();

        text.push_str(
          cell
            .filter(|cell| cell.has_contents())
            .map_or(" ", vt100::Cell::contents),
        );

        let span = Span::new(start, text.len());

        let span = match cell {
          Some(cell) => Self::style(span, cell, theme),
          None => span,
        };

        let point = Point {
          col,
          line: top + usize::from(row),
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
          Some((at, link))
            if *at == point.line
              && (link.start..link.end).contains(&usize::from(col)) =>
          {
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

  pub(crate) fn resize(&mut self, area: [f32; 2], cell: f32) -> bool {
    self.area = Some(area);

    let [width, height] = area;

    let rows = Self::cells(height, Self::CELL_HEIGHT);

    let cols = Self::cells(width, cell);

    let (current_rows, current_cols) = self.parser.screen().size();

    if (current_rows.get(), current_cols.get()) == (rows, cols) {
      return false;
    }

    let offset = self.parser.screen().scrollback();

    self.parser.set_size(
      NonZeroU16::new(rows).unwrap(),
      NonZeroU16::new(cols).unwrap(),
    );

    self.parser.screen_mut().set_scrollback(offset);

    #[cfg(not(target_arch = "wasm32"))]
    if let Some(pty) = &self.pty {
      pty.resize(rows, cols);
    }

    true
  }

  fn reveal(&mut self, line: usize) -> Option<u16> {
    let screen = self.parser.screen();

    let length = screen.scrollback_len();

    let rows = usize::from(screen.size().0.get());

    let index = line.checked_sub(self.parser.callbacks().dropped)?;

    if index >= length + rows {
      return None;
    }

    let top = length - screen.scrollback();

    if (top..top + rows).contains(&index) {
      return u16::try_from(index - top).ok();
    }

    if index >= length {
      self.parser.screen_mut().set_scrollback(0);
      return u16::try_from(index - length).ok();
    }

    self.parser.screen_mut().set_scrollback(length - index);

    Some(0)
  }

  pub(crate) fn scroll(&mut self, dy: f32) {
    let bytes = self.scrolled(dy);
    self.write(&bytes);
  }

  fn scrolled(&mut self, dy: f32) -> Vec<u8> {
    self.wheel += dy;

    let lines = (self.wheel / Self::CELL_HEIGHT).trunc();

    self.wheel -= lines * Self::CELL_HEIGHT;

    #[expect(clippy::cast_possible_truncation)]
    let lines = lines as isize;

    if self.parser.screen().alternate_screen() {
      let key = KeyEvent {
        key: if lines > 0 { Key::Up } else { Key::Down },
        mods: Mods::default(),
      };

      return self
        .encode(&key)
        .unwrap_or_default()
        .repeat(lines.unsigned_abs());
    }

    let offset = self
      .parser
      .screen()
      .scrollback()
      .saturating_add_signed(lines);

    self.parser.screen_mut().set_scrollback(offset);

    if self.parser.screen().scrollback() == 0 {
      self.unseen = false;
    }

    Vec::new()
  }

  pub(crate) fn selected(&mut self) -> Option<String> {
    let (start, end) = self.selection?.bounds();

    let screen = self.parser.screen();

    let offset = screen.scrollback();

    let (rows, cols) = screen.size();

    let last = cols.get() - 1;

    let dropped = self.parser.callbacks().dropped;

    let bottom =
      dropped + screen.scrollback_len() + usize::from(rows.get()) - 1;

    let start = start.max(Point {
      col: 0,
      line: dropped,
    });

    let end = end.min(Point {
      col: last,
      line: bottom,
    });

    let mut text = String::new();

    for line in start.line..=end.line {
      let Some(row) = self.reveal(line) else {
        continue;
      };

      let screen = self.parser.screen();

      let cells = Self::contents(
        screen,
        row,
        if line == start.line { start.col } else { 0 },
        if line == end.line {
          end.col.min(last)
        } else {
          last
        },
      );

      if line != end.line && screen.row_wrapped(row) {
        text.push_str(&cells);
      } else {
        text.push_str(cells.trim_end());

        if line != end.line {
          text.push('\n');
        }
      }
    }

    self.parser.screen_mut().set_scrollback(offset);

    Some(text)
  }

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn spawn(
    id: u32,
    cwd: &Utf8Path,
    waker: Option<Waker>,
  ) -> Result<Self> {
    let (rows, cols) =
      (vt100::Parser::DEFAULT_ROWS, vt100::Parser::DEFAULT_COLS);

    Ok(Self {
      pty: Some(Pty::spawn(cwd, rows.get(), cols.get(), waker)?),
      ..Self::new(id)
    })
  }

  fn style(span: Span, cell: &vt100::Cell, theme: &Theme) -> Span {
    let p = theme.palette;

    let (fg, bg) = (
      Self::color(cell.fgcolor(), theme.dark),
      Self::color(cell.bgcolor(), theme.dark),
    );

    let (fg, bg) = if cell.inverse() {
      (Some(bg.unwrap_or(p.bg_page)), Some(fg.unwrap_or(p.ink)))
    } else {
      (fg, bg)
    };

    let fg = if cell.dim() {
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

    let span = if cell.bold() { span.bold() } else { span };

    let span = if cell.italic() { span.italic() } else { span };

    if cell.underline() {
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

  fn top(&self) -> usize {
    let screen = self.parser.screen();

    self.parser.callbacks().dropped + screen.scrollback_len()
      - screen.scrollback()
  }

  fn word(&self, point: Point) -> Option<Region> {
    let row = u16::try_from(point.line.checked_sub(self.top())?).ok()?;

    let screen = self.parser.screen();

    let cols = screen.size().1.get();

    let word = |col: u16| {
      Self::contents(screen, row, col, col)
        .chars()
        .next()
        .is_some_and(|c| !Hyperlink::separator(c))
    };

    let point = match screen.cell(row, point.col) {
      Some(cell) if cell.is_wide_continuation() => Point {
        col: point.col - 1,
        line: point.line,
      },
      _ => point,
    };

    if !word(point.col) {
      return None;
    }

    let start = (0..point.col)
      .rev()
      .take_while(|col| {
        word(*col)
          || screen
            .cell(row, *col)
            .is_some_and(vt100::Cell::is_wide_continuation)
      })
      .last()
      .unwrap_or(point.col);

    let end = (point.col..cols)
      .take_while(|col| {
        word(*col)
          || screen
            .cell(row, *col)
            .is_some_and(vt100::Cell::is_wide_continuation)
      })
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

  #[cfg(not(target_arch = "wasm32"))]
  fn write(&mut self, bytes: &[u8]) {
    if let Some(pty) = &mut self.pty {
      pty.write(bytes);
    }
  }

  #[cfg(target_arch = "wasm32")]
  #[expect(clippy::unused_self)]
  fn write(&mut self, _: &[u8]) {}
}

#[cfg(test)]
mod tests {
  use {super::*, rune::Mods};

  fn terminal(output: &str) -> Terminal {
    let mut terminal = Terminal::canned(1, "");

    terminal.resize([80.0, 44.0], 7.2);

    terminal.feed(output);

    terminal
  }

  fn point(line: usize, col: u16) -> Point {
    Point { col, line }
  }

  fn region(anchor: (usize, u16), head: (usize, u16)) -> Region {
    Region {
      anchor: point(anchor.0, anchor.1),
      head: point(head.0, head.1),
    }
  }

  #[cfg(not(target_arch = "wasm32"))]
  #[test]
  fn busy() {
    let mut terminal =
      Terminal::spawn(1, Utf8Path::new(env!("CARGO_MANIFEST_DIR")), None)
        .unwrap();

    assert!(!terminal.busy());

    terminal.key(&KeyEvent {
      key: Key::Text(
        "sh -c \"printf '%s%s\\n' foo bar; exec sleep 5\"\r".into(),
      ),
      mods: Mods::default(),
    });

    while !terminal
      .parser
      .screen()
      .contents()
      .lines()
      .any(|line| line == "foobar")
    {
      terminal.pump();
    }

    assert!(terminal.busy());

    assert!(!Terminal::canned(1, "").busy());
  }

  #[test]
  fn clear() {
    let mut terminal = terminal("foo\r\nbar\r\nbaz");

    terminal.selection = Some(region((0, 0), (0, 2)));

    terminal.clear();

    assert_eq!(
      (
        terminal.render(&Theme::new(true, false), false).0,
        terminal.selection,
        terminal.parser.screen().scrollback_len(),
        terminal.top(),
      ),
      ("baz \n".into(), None, 0, 2),
    );

    let mut other = self::terminal("foo");

    other.clear();

    assert_eq!(other.render(&Theme::new(true, false), false).0, "foo \n");
  }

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
  }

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
  fn encode() {
    #[track_caller]
    fn case(output: &str, key: Key, mods: Mods, expected: Option<&[u8]>) {
      assert_eq!(
        terminal(output).encode(&KeyEvent { key, mods }),
        expected.map(<[u8]>::to_vec),
      );
    }

    let ctrl = Mods {
      ctrl: true,
      ..Mods::default()
    };

    let alt = Mods {
      alt: true,
      ..Mods::default()
    };

    let shift = Mods {
      shift: true,
      ..Mods::default()
    };

    case("", Key::Text("foo".into()), Mods::default(), Some(b"foo"));
    case("", Key::Text("c".into()), ctrl, Some(b"\x03"));
    case("", Key::Text("\x04".into()), ctrl, Some(b"\x04"));
    case("", Key::Text("[".into()), ctrl, Some(b"\x1b"));
    case("", Key::Text("foo".into()), ctrl, None);
    case("", Key::Command('d'), ctrl, Some(b"\x04"));
    case("", Key::Command('d'), Mods::default(), None);
    case("", Key::Enter, Mods::default(), Some(b"\r"));
    case("", Key::Backspace, Mods::default(), Some(b"\x7f"));
    case("", Key::Backspace, alt, Some(b"\x1b\x7f"));
    case("", Key::Tab, Mods::default(), Some(b"\t"));
    case("", Key::Tab, shift, Some(b"\x1b[Z"));
    case("", Key::Escape, Mods::default(), Some(b"\x1b"));
    case("", Key::Up, Mods::default(), Some(b"\x1b[A"));
    case("\x1b[?1h", Key::Up, Mods::default(), Some(b"\x1bOA"));
    case("", Key::Left, alt, Some(b"\x1bb"));
    case("", Key::Right, alt, Some(b"\x1bf"));
    case("", Key::Home, Mods::default(), Some(b"\x1b[H"));
    case("", Key::End, Mods::default(), Some(b"\x1b[F"));
    case("", Key::Delete, Mods::default(), Some(b"\x1b[3~"));
    case("", Key::PageUp, Mods::default(), Some(b"\x1b[5~"));
    case("", Key::Function(2), Mods::default(), Some(b"\x1bOQ"));
    case("", Key::Function(5), Mods::default(), Some(b"\x1b[15~"));
    case("", Key::Function(13), Mods::default(), None);
  }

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
  fn pasted() {
    #[track_caller]
    fn case(output: &str, text: &str, expected: &str) {
      assert_eq!(terminal(output).pasted(text), expected);
    }

    case("", "foo\nbar\r\n", "foo\rbar\r");
    case("\x1b[?2004h", "foo", "\x1b[200~foo\x1b[201~");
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

    let cursor = Color::srgba(Terminal::CURSOR_DARK);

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

    terminal.link = Some((
      1,
      Hyperlink {
        end: 3,
        start: 1,
        target: "foo".into(),
      },
    ));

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

  #[test]
  fn scroll() {
    #[track_caller]
    fn case(
      terminal: &mut Terminal,
      theme: &Theme,
      lines: f32,
      expected: (&str, bool),
    ) {
      assert_eq!(terminal.scrolled(Terminal::CELL_HEIGHT * lines), b"");

      assert_eq!(
        (terminal.render(theme, false).0.as_str(), terminal.unseen),
        expected,
      );
    }

    let theme = Theme::new(true, false);

    let mut terminal = terminal("foo\r\nbar\r\nbaz\r\nqux");

    case(&mut terminal, &theme, 1.5, ("bar\nbaz", false));

    case(&mut terminal, &theme, 0.5, ("foo\nbar", false));

    case(&mut terminal, &theme, 5.0, ("foo\nbar", false));

    terminal.feed("\r\nquux");

    assert!(terminal.unseen);

    case(&mut terminal, &theme, -1.0, ("bar\nbaz", true));

    terminal.paste("");

    assert_eq!(
      (terminal.render(&theme, false).0.as_str(), terminal.unseen),
      ("qux\nquux ", false),
    );

    case(&mut terminal, &theme, 1.0, ("baz\nqux", false));

    case(&mut terminal, &theme, -1.0, ("qux\nquux ", false));

    terminal.feed("\x1b[?1049h");

    assert_eq!(
      terminal.scrolled(Terminal::CELL_HEIGHT * 2.0),
      b"\x1b[A\x1b[A",
    );

    assert_eq!(terminal.scrolled(-Terminal::CELL_HEIGHT), b"\x1b[B");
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
        (
          terminal.selected().as_deref(),
          terminal.parser.screen().scrollback(),
        ),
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

    terminal.selection = Some(region((0, 0), (1, 9)));

    assert_eq!(terminal.selected().as_deref(), Some("1"));
  }

  #[test]
  fn resize() {
    let mut terminal = Terminal::canned(1, "");

    assert!(!terminal.refit(8.0));

    assert!(terminal.resize([80.0, 44.0], 7.2));

    assert!(!terminal.resize([80.0, 44.0], 7.2));

    terminal.feed("foo\r\nbar\r\nbaz");

    terminal.scrolled(Terminal::CELL_HEIGHT);

    assert_eq!(
      terminal.parser.screen().size(),
      (NonZeroU16::new(2).unwrap(), NonZeroU16::new(10).unwrap(),)
    );

    assert!(terminal.refit(8.0));

    assert_eq!(
      (
        terminal.parser.screen().size(),
        terminal.parser.screen().scrollback()
      ),
      (
        (NonZeroU16::new(2).unwrap(), NonZeroU16::new(9).unwrap()),
        1
      ),
    );

    assert!(terminal.resize([0.0, 0.0], 7.2));

    assert_eq!(
      terminal.parser.screen().size(),
      (NonZeroU16::new(1).unwrap(), NonZeroU16::new(1).unwrap(),)
    );
  }

  #[cfg(not(target_arch = "wasm32"))]
  #[test]
  fn spawn() {
    let mut terminal =
      Terminal::spawn(1, Utf8Path::new(env!("CARGO_MANIFEST_DIR")), None)
        .unwrap();

    terminal.key(&KeyEvent {
      key: Key::Text("printf 'foo%s\\n' bar; exit\r".into()),
      mods: Mods::default(),
    });

    let mut output = String::new();

    while !terminal.exited() {
      terminal.pump();
      output = terminal.parser.screen().contents();
    }

    assert!(output.lines().any(|line| line == "foobar"), "{output}");
  }
}
