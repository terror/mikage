use super::*;

pub(crate) struct Terminal {
  area: Option<[f32; 2]>,
  pub(crate) id: u32,
  parser: vt100::Parser,
  #[cfg(not(target_arch = "wasm32"))]
  pty: Option<Pty>,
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

  pub(crate) fn canned(id: u32, output: &str) -> Self {
    let mut parser = vt100::Parser::new(
      vt100::Parser::DEFAULT_ROWS,
      vt100::Parser::DEFAULT_COLS,
      Self::SCROLLBACK,
    );

    parser.process(output.as_bytes());

    Self {
      area: None,
      id,
      parser,
      #[cfg(not(target_arch = "wasm32"))]
      pty: None,
    }
  }

  fn cells(length: f32, cell: f32) -> u16 {
    let count = ((length - 2.0 * Self::PADDING) / cell)
      .floor()
      .clamp(1.0, f32::from(u16::MAX));

    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let count = count as u16;

    count
  }

  fn color(color: vt100::Color, dark: bool) -> Option<Color> {
    match color {
      vt100::Color::Default => None,
      vt100::Color::Idx(index) => Some(Self::indexed(index, dark)),
      vt100::Color::Rgb(r, g, b) => Some(Color::srgba_u8(r, g, b, 255)),
    }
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

  pub(crate) fn feed(&mut self, output: &str) {
    self.parser.process(output.as_bytes());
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

    self.write(&bytes);

    true
  }

  pub(crate) fn paste(&mut self, text: &str) {
    let text = self.pasted(text);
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

  #[cfg(not(target_arch = "wasm32"))]
  pub(crate) fn pump(&mut self) -> bool {
    let Some(pty) = &mut self.pty else {
      return false;
    };

    let output = pty.read();

    if output.is_empty() {
      return false;
    }

    self.parser.process(&output);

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

  pub(crate) fn render(
    &self,
    theme: &Theme,
    focused: bool,
  ) -> (String, Vec<Span>) {
    let dark = theme.dark;

    let screen = self.parser.screen();

    let (rows, cols) = screen.size();

    let cursor = (!screen.hide_cursor()).then(|| screen.cursor_position());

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

    self.parser.screen_mut().set_size(
      NonZeroU16::new(rows).unwrap(),
      NonZeroU16::new(cols).unwrap(),
    );

    #[cfg(not(target_arch = "wasm32"))]
    if let Some(pty) = &self.pty {
      pty.resize(rows, cols);
    }

    true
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
      area: None,
      id,
      parser: vt100::Parser::new(rows, cols, Self::SCROLLBACK),
      pty: Some(Pty::spawn(cwd, rows.get(), cols.get(), waker)?),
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
  }

  #[test]
  fn resize() {
    let mut terminal = Terminal::canned(1, "");

    assert!(!terminal.refit(8.0));

    assert!(terminal.resize([80.0, 44.0], 7.2));

    assert!(!terminal.resize([80.0, 44.0], 7.2));

    assert_eq!(
      terminal.parser.screen().size(),
      (NonZeroU16::new(2).unwrap(), NonZeroU16::new(10).unwrap(),)
    );

    assert!(terminal.refit(8.0));

    assert_eq!(
      terminal.parser.screen().size(),
      (NonZeroU16::new(2).unwrap(), NonZeroU16::new(9).unwrap(),)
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
