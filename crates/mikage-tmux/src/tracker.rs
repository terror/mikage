use super::*;

#[derive(Default)]
pub(crate) struct Tracker {
  parser: vte::Parser,
  styles: Styles,
  tail: Vec<u8>,
}

impl Tracker {
  pub(crate) fn feed(&mut self, data: &[u8]) {
    self.parser.advance(&mut self.styles, data);
    self.tail.extend(data);
    self.tail.drain(..self.tail.len().saturating_sub(3));
  }

  pub(crate) fn partial(&self) -> &[u8] {
    let Some(start) = self
      .tail
      .iter()
      .rposition(|byte| !(0x80..=0xbf).contains(byte))
    else {
      return &[];
    };

    let length = match self.tail[start] {
      0xc0..=0xdf => 2,
      0xe0..=0xef => 3,
      0xf0..=0xf7 => 4,
      _ => 0,
    };

    if self.tail.len() - start < length {
      &self.tail[start..]
    } else {
      &[]
    }
  }

  pub(crate) fn saved(&self) -> Vec<u8> {
    self.styles.saved().sequence()
  }

  pub(crate) fn style(&self) -> Vec<u8> {
    self.styles.current.sequence()
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const OPERATIONS: &[&str] = &[
    "\x1b7",
    "\x1b8",
    "\x1b[0m",
    "\x1b[1m",
    "\x1b[22m",
    "\x1b[23m",
    "\x1b[24m",
    "\x1b[27m",
    "\x1b[38;2;{n};{n};{n}m",
    "\x1b[38;5;{n}m",
    "\x1b[39m",
    "\x1b[3m",
    "\x1b[3{c}m",
    "\x1b[48;2;{n};{n};{n}m",
    "\x1b[48;5;{n}m",
    "\x1b[49m",
    "\x1b[4m",
    "\x1b[4{c}m",
    "\x1b[7m",
    "\x1b[9{c}m",
    "\x1b[10{c}m",
    "\x1b[1;3{c};4{c}m",
    "\x1b[>4m",
    "\x1b[m",
    "\x1b]0;\x1b[1mfoo\x07",
    "\x1bc",
    "foo",
  ];

  fn feed(tc: &TestCase, tracker: &mut Tracker, data: &[u8]) {
    let mut data = data;

    while !data.is_empty() {
      let length = tc.draw_silent(
        generators::integers::<usize>()
          .min_value(1)
          .max_value(data.len()),
      );

      let (chunk, rest) = data.split_at(length);

      tracker.feed(chunk);

      data = rest;
    }
  }

  #[hegel::test]
  fn partial_characters_are_tracked(tc: TestCase) {
    let text = tc.draw(generators::text());

    let length = tc.draw(generators::integers::<usize>().max_value(text.len()));

    let boundary = (0..=length)
      .rev()
      .find(|&index| text.is_char_boundary(index))
      .unwrap();

    let mut tracker = Tracker::default();

    feed(&tc, &mut tracker, &text.as_bytes()[..length]);

    assert_eq!(tracker.partial(), &text.as_bytes()[boundary..length]);
  }

  #[test]
  fn styles() {
    #[track_caller]
    fn case(data: &[u8], expected: &[u8]) {
      let mut tracker = Tracker::default();

      tracker.feed(data);

      assert_eq!(
        tracker.style().escape_ascii().to_string(),
        expected.escape_ascii().to_string()
      );
    }

    case(b"", b"");
    case(b"foo", b"");
    case(b"\x1b[1m\x1b[m", b"");
    case(b"\x1b[1;2;3;4;5;7;8;9;53m", b"\x1b[0;5;1;8;2;3;53;7;9;4m");
    case(b"\x1b[1;2m\x1b[22m", b"");
    case(b"\x1b[3m\x1b[23m", b"");
    case(b"\x1b[4m\x1b[24m", b"");
    case(b"\x1b[6m\x1b[25m", b"");
    case(b"\x1b[7m\x1b[27m", b"");
    case(b"\x1b[8m\x1b[28m", b"");
    case(b"\x1b[9m\x1b[29m", b"");
    case(b"\x1b[53m\x1b[55m", b"");
    case(b"\x1b[31;42m\x1b[39m", b"\x1b[0;42m");
    case(b"\x1b[31;42m\x1b[49m", b"\x1b[0;31m");
    case(b"\x1b[97;107m", b"\x1b[0;107;97m");
    case(b"\x1b[4:3m", b"\x1b[0;4:3m");
    case(b"\x1b[4:3m\x1b[4:0m", b"");
    case(b"\x1b[21m", b"\x1b[0;21m");
    case(b"\x1b[38;5;1;48;2;2;3;4m", b"\x1b[0;48;2;2;3;4;38;5;1m");
    case(b"\x1b[38:2::1:2:3m", b"\x1b[0;38:2:0:1:2:3m");
    case(b"\x1b[58;5;1m", b"\x1b[0;58;5;1m");
    case(b"\x1b[58;5;1m\x1b[59m", b"");
    case(b"\x1b[1;38;3;1m", b"\x1b[0;1m");
    case(b"\x1b[1;38;5m", b"\x1b[0;1m");
    case(b"\x1b[1m\x1b[>4m", b"\x1b[0;1m");
    case(b"\x1b[1m\x1b7\x1b[m\x1b8", b"\x1b[0;1m");
    case(b"\x1b[1m\x1b[s\x1b[m\x1b[u", b"\x1b[0;1m");
    case(b"\x1b[1m\x1b[?1048h\x1b[m\x1b[?1048l", b"\x1b[0;1m");
    case(b"\x1b[1m\x1b8", b"");
    case(b"\x1b[1m\x1b[?1049h\x1b[3m\x1b[?1049l", b"\x1b[0;1m");
    case(b"\x1b[1m\x1b[?1049h\x1b[3m", b"\x1b[0;1;3m");
    case(
      b"\x1b[1m\x1b7\x1b[?47h\x1b[3m\x1b7\x1b[?47l\x1b8",
      b"\x1b[0;1m",
    );
    case(b"\x1b[1m\x1b7\x1b[?1047h\x1b[m\x1b8", b"");
    case(b"\x1b[1m\x1b7\x1b[!p\x1b8", b"");
    case(b"\x1b[1m\x1b7\x1bc\x1b8", b"");
    case(b"\x1b]0;\x1b[1mfoo\x07", b"\x1b[0;1m");
    case(b"\x1b[1", b"");
  }

  #[hegel::test]
  fn styles_match_the_emulator(tc: TestCase) {
    let count = tc.draw(generators::integers::<u8>().max_value(20));

    let stream = (0..count)
      .map(|_| {
        let c = tc.draw_silent(generators::integers::<u8>().max_value(7));
        let n = tc.draw_silent(generators::integers::<u8>());

        tc.draw_silent(generators::sampled_from(OPERATIONS))
          .replace("{c}", &c.to_string())
          .replace("{n}", &n.to_string())
      })
      .collect::<String>();

    tc.note(&format!("{stream:?}"));

    let mut tracker = Tracker::default();

    feed(&tc, &mut tracker, stream.as_bytes());

    let terminal = |data: &[u8]| {
      let mut terminal = vt100::Parser::new(
        NonZeroU16::new(24).unwrap(),
        NonZeroU16::new(80).unwrap(),
        0,
      );

      terminal.process(data);

      terminal.screen().attributes_formatted()
    };

    assert_eq!(terminal(&tracker.style()), terminal(stream.as_bytes()),);
  }
}
