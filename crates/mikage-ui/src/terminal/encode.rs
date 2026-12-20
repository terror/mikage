use super::*;

impl Terminal {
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

      let prefix = if self.vt.application_cursor() {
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

  pub(crate) fn key(&mut self, event: &KeyEvent) -> bool {
    let Some(bytes) = self.encode(event) else {
      return false;
    };

    self.bottom();

    self.write(&bytes);

    true
  }

  pub(crate) fn paste(&mut self, text: &str) {
    let text = self.pasted(text);
    self.bottom();
    self.write(text.as_bytes());
  }

  fn pasted(&self, text: &str) -> String {
    let text = text.replace("\r\n", "\r").replace('\n', "\r");

    if self.vt.bracketed_paste() {
      format!("\x1b[200~{text}\x1b[201~")
    } else {
      text
    }
  }

  pub(crate) fn scroll(&mut self, dy: f32) {
    let bytes = self.scrolled(dy);
    self.write(&bytes);
  }

  pub(super) fn scrolled(&mut self, dy: f32) -> Vec<u8> {
    self.wheel += dy;

    let lines = (self.wheel / Self::CELL_HEIGHT).trunc();

    self.wheel -= lines * Self::CELL_HEIGHT;

    #[expect(clippy::cast_possible_truncation)]
    let lines = lines as isize;

    if self.vt.alternate() {
      let key = KeyEvent {
        key: if lines > 0 { Key::Up } else { Key::Down },
        mods: Mods::default(),
      };

      return self
        .encode(&key)
        .unwrap_or_default()
        .repeat(lines.unsigned_abs());
    }

    self.vt.scroll(lines);

    if self.vt.scrollback() == 0 {
      self.unseen = false;
    }

    Vec::new()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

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
  fn pasted() {
    #[track_caller]
    fn case(output: &str, text: &str, expected: &str) {
      assert_eq!(terminal(output).pasted(text), expected);
    }

    case("", "foo\nbar\r\n", "foo\rbar\r");
    case("\x1b[?2004h", "foo", "\x1b[200~foo\x1b[201~");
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
}
