use super::*;

const MODES: &[(&str, &[u8])] = &[
  ("?bracket_paste_flag,1,0", b"\x1b[?2004h"),
  ("?cursor_flag,0,1", b"\x1b[?25l"),
  ("?insert_flag,1,0", b"\x1b[4h"),
  ("?keypad_cursor_flag,1,0", b"\x1b[?1h"),
  ("?keypad_flag,1,0", b"\x1b="),
  ("?mouse_all_flag,1,0", b"\x1b[?1003h"),
  ("?mouse_button_flag,1,0", b"\x1b[?1002h"),
  ("?mouse_standard_flag,1,0", b"\x1b[?1000h"),
  ("?mouse_utf8_flag,1,0", b"\x1b[?1005h"),
  ("?mouse_sgr_flag,1,0", b"\x1b[?1006h"),
  ("?wrap_flag,0,1", b"\x1b[?7l"),
];

const RESET: &[u8] = b"\x1b[m\x0f\x1b]8;;\x1b\\";

#[derive(Debug, PartialEq)]
pub struct Snapshot {
  pub data: Vec<u8>,
  pub pane: PaneId,
  pub size: Size,
}

impl Snapshot {
  pub(crate) fn commands(pane: PaneId) -> [String; 6] {
    let format = MODES.iter().fold(
      String::from(
        "#{pane_width} #{pane_height} #{cursor_x} #{cursor_y} \
         #{scroll_region_upper} #{scroll_region_lower} #{?origin_flag,1,0} \
         #{?alternate_on,1,0} #{alternate_saved_x} #{alternate_saved_y}",
      ),
      |format, (condition, _)| format!("{format} #{{{condition}}}"),
    );

    [
      format!("refresh-client -A '{pane}:pause'"),
      format!("capture-pane -e -N -p -t {pane}"),
      format!("capture-pane -a -e -N -p -q -t {pane}"),
      format!("display-message -p -t {pane} '{format}'"),
      format!("capture-pane -C -P -p -t {pane}"),
      format!("refresh-client -A '{pane}:continue'"),
    ]
  }

  fn cursor(
    data: &mut Vec<u8>,
    lines: &[Vec<u8>],
    columns: u16,
    top: u16,
    x: u16,
    y: u16,
  ) {
    let row = u32::from(y.saturating_sub(top)) + 1;

    if x < columns {
      data.extend(format!("\x1b[{row};{}H", x + 1).bytes());
      return;
    }

    let line = lines.get(usize::from(y)).map_or_default(Vec::as_slice);

    data.extend(RESET);

    if Self::width(line) < usize::from(columns) {
      data.extend(format!("\x1b[{row};{columns}H ").bytes());
      return;
    }

    for line in lines.iter().take(y.into()) {
      data.extend(Self::split(line).0);
    }

    data.extend(format!("\x1b[{row};1H").bytes());
    data.extend(line);
  }

  fn draw(data: &mut Vec<u8>, lines: &[Vec<u8>]) {
    for (row, line) in lines.iter().enumerate() {
      if line.is_empty() {
        continue;
      }

      data.extend(format!("\x1b[{};1H", row + 1).bytes());
      data.extend(line);
    }
  }

  pub(crate) fn new(
    pane: PaneId,
    visible: &[Vec<u8>],
    saved: &[Vec<u8>],
    state: &[u8],
    pending: &[u8],
    tracker: &Tracker,
  ) -> Option<Self> {
    let mut fields = Fields(state);

    let columns = fields.integer::<u16>()?;
    let rows = fields.integer::<u16>()?;
    let x = fields.integer::<u16>()?;
    let y = fields.integer::<u16>()?;
    let upper = fields.integer::<u16>()?;
    let lower = fields.integer::<u16>()?;
    let origin = fields.integer::<u8>()? == 1;
    let alternate = fields.integer::<u8>()? == 1;
    let saved_x = fields.integer::<u32>()?;
    let saved_y = fields.integer::<u32>()?;

    let mut data = b"\x1bc\x1b)0".to_vec();

    let main = if alternate { saved } else { visible };

    Self::draw(&mut data, main);

    if let (Ok(x), Ok(y)) = (u16::try_from(saved_x), u16::try_from(saved_y)) {
      Self::cursor(&mut data, main, columns, 0, x, y);
      data.extend(RESET);
      data.extend(tracker.saved());
      data.extend(b"\x1b7");
    }

    if alternate {
      data.extend(b"\x1b[?1049h");
      data.extend(RESET);
      Self::draw(&mut data, visible);
    }

    data.extend(
      format!("\x1b[{};{}r", u32::from(upper) + 1, u32::from(lower) + 1)
        .bytes(),
    );

    let top = if origin {
      data.extend(b"\x1b[?6h");
      upper
    } else {
      0
    };

    Self::cursor(&mut data, visible, columns, top, x, y);

    data.extend(RESET);

    for (_, sequence) in MODES {
      if fields.integer::<u8>()? == 1 {
        data.extend(*sequence);
      }
    }

    data.extend(tracker.style());

    let pending = unescape(pending)?;

    if pending.is_empty() {
      data.extend(tracker.partial());
    }

    data.extend(pending);

    Some(Self {
      data,
      pane,
      size: Size { columns, rows },
    })
  }

  fn split(line: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let mut sequences = Vec::new();
    let mut text = Vec::new();

    let mut bytes = line.iter().copied();

    while let Some(byte) = bytes.next() {
      if byte == 0x0e || byte == 0x0f {
        sequences.push(byte);
        continue;
      }

      if byte != 0x1b {
        text.push(byte);
        continue;
      }

      let introducer = bytes.next();

      sequences.push(byte);
      sequences.extend(introducer);

      let mut previous = 0;

      for byte in bytes.by_ref() {
        sequences.push(byte);

        if match introducer {
          Some(b'[') => (0x40..=0x7e).contains(&byte),
          Some(b']') => byte == 0x07 || (previous, byte) == (0x1b, b'\\'),
          _ => true,
        } {
          break;
        }

        previous = byte;
      }
    }

    (sequences, text)
  }

  fn width(line: &[u8]) -> usize {
    Self::split(line)
      .1
      .utf8_chunks()
      .flat_map(|chunk| chunk.valid().chars())
      .fold(0, |width, character| {
        if character == '\t' {
          (width / 8 + 1) * 8
        } else {
          width + character.width().unwrap_or(0)
        }
      })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const PARTIAL: &[&[u8]] = &[b"", b"\xc3", b"\xe6\xbc"];

  const PENDING: &[&[u8]] = &[
    b"",
    b"\x1b",
    b"\x1b[",
    b"\x1b[3",
    b"\x1b[38;5;",
    b"\x1b]0;foo",
  ];

  const SEQUENCES: &[&[u8]] = &[
    b"\x0e",
    b"\x0f",
    b"\x1b[m",
    b"\x1b[1m",
    b"\x1b[38;2;1;2;3m",
    b"\x1b]8;;\x1b\\",
    b"\x1b]8;id=foo;bar\x1b\\",
    b"\x1b]8;;foo\x07",
  ];

  type Grid = Vec<Vec<(char, Pen)>>;

  #[derive(Debug)]
  struct Pane {
    alternate: bool,
    columns: u16,
    id: u32,
    lower: u16,
    modes: Vec<bool>,
    origin: bool,
    pending: Vec<u8>,
    rows: u16,
    saved: Grid,
    saved_cursor: Option<(u16, u16)>,
    stream: Vec<u8>,
    upper: u16,
    visible: Grid,
    x: u16,
    y: u16,
  }

  #[derive(Clone, Copy, Debug, Default, PartialEq)]
  struct Pen {
    background: Option<u8>,
    bold: bool,
    foreground: Option<u8>,
  }

  impl Pane {
    fn draw(tc: &TestCase, alternate: bool) -> Self {
      let integer = |min: u16, max: u16| {
        tc.draw_silent(
          generators::integers::<u16>().min_value(min).max_value(max),
        )
      };

      let columns = integer(1, 20);
      let rows = integer(1, 8);
      let upper = integer(0, rows.saturating_sub(2));

      let lower = if rows == 1 {
        0
      } else {
        integer(upper + 1, rows - 1)
      };

      let origin = tc.draw_silent(generators::booleans());

      let y = if origin {
        integer(upper, lower)
      } else {
        integer(0, rows - 1)
      };

      let x = integer(0, columns);

      let full = |x: u16, y: u16| {
        (x == columns && tc.draw_silent(generators::booleans())).then_some(y)
      };

      let saved_cursor = (alternate || tc.draw_silent(generators::booleans()))
        .then(|| (integer(0, columns), integer(0, rows - 1)));

      let saved = if let (true, Some((x, y))) = (alternate, saved_cursor) {
        grid(tc, columns, rows, full(x, y))
      } else {
        vec![Vec::new()]
      };

      let mouse = integer(0, 3);

      Self {
        alternate,
        columns,
        id: tc.draw_silent(generators::integers::<u32>()),
        lower,
        modes: MODES
          .iter()
          .map(|(condition, _)| match *condition {
            "?mouse_all_flag,1,0" => mouse == 3,
            "?mouse_button_flag,1,0" => mouse == 2,
            "?mouse_standard_flag,1,0" => mouse == 1,
            _ => tc.draw_silent(generators::booleans()),
          })
          .collect(),
        origin,
        pending: tc.draw_silent(generators::sampled_from(PENDING)).into(),
        rows,
        saved,
        saved_cursor,
        stream: Vec::new(),
        upper,
        visible: grid(tc, columns, rows, full(x, y)),
        x,
        y,
      }
    }

    fn mode(&self, sequence: &[u8]) -> bool {
      MODES
        .iter()
        .zip(&self.modes)
        .any(|((_, candidate), mode)| *candidate == sequence && *mode)
    }

    fn snapshot(&self, tc: &TestCase) -> Snapshot {
      tc.note(&format!("{self:?}"));

      Snapshot::new(
        PaneId(self.id),
        &lines(&self.visible),
        &lines(&self.saved),
        self.state().as_bytes(),
        &escape(tc, &self.pending),
        &self.tracker(),
      )
      .unwrap()
    }

    fn state(&self) -> String {
      let (saved_x, saved_y) = self
        .saved_cursor
        .map_or((u32::MAX, u32::MAX), |(x, y)| (x.into(), y.into()));

      [
        self.columns.into(),
        self.rows.into(),
        self.x.into(),
        self.y.into(),
        self.upper.into(),
        self.lower.into(),
        self.origin.into(),
        self.alternate.into(),
        saved_x,
        saved_y,
      ]
      .into_iter()
      .chain(self.modes.iter().map(|&mode| mode.into()))
      .map(|field: u32| field.to_string())
      .collect::<Vec<String>>()
      .join(" ")
    }

    fn terminal(&self, tc: &TestCase) -> vt100::Parser {
      let mut terminal = vt100::Parser::new(
        NonZeroU16::new(self.rows).unwrap(),
        NonZeroU16::new(self.columns).unwrap(),
        0,
      );

      terminal.process(&self.snapshot(tc).data);

      terminal
    }

    fn tracker(&self) -> Tracker {
      let mut tracker = Tracker::default();

      tracker.feed(&self.stream);

      tracker
    }
  }

  #[track_caller]
  fn assert_grid(screen: &vt100::Screen, grid: &Grid, columns: u16) {
    for (row, cells) in (0..).zip(grid) {
      let mut column = 0;

      for &(character, pen) in cells {
        let cell = screen.cell(row, column).unwrap();

        assert_eq!(
          (cell.contents(), cell.bold(), cell.fgcolor(), cell.bgcolor(),),
          (
            character.to_string().as_str(),
            pen.bold,
            color(pen.foreground),
            color(pen.background),
          ),
        );

        column += width(character);
      }

      for column in column..columns {
        let cell = screen.cell(row, column).unwrap();

        assert_eq!(
          (cell.contents().trim(), cell.bgcolor()),
          ("", vt100::Color::Default),
        );
      }
    }
  }

  fn color(color: Option<u8>) -> vt100::Color {
    color.map_or(vt100::Color::Default, vt100::Color::Idx)
  }

  fn grid(tc: &TestCase, columns: u16, rows: u16, full: Option<u16>) -> Grid {
    let mut pen = Pen::default();

    (0..rows)
      .map(|row| {
        let limit = if full == Some(row) {
          columns
        } else {
          tc.draw_silent(generators::integers::<u16>().max_value(columns))
        };

        let mut cells = Vec::new();
        let mut used = 0;

        while used < limit {
          if tc.draw_silent(generators::weighted_booleans(0.2)) {
            let color =
              generators::optional(generators::integers::<u8>().max_value(7));

            pen = Pen {
              background: tc.draw_silent(color),
              bold: tc.draw_silent(generators::booleans()),
              foreground: tc.draw_silent(generators::optional(
                generators::integers::<u8>().max_value(7),
              )),
            };
          }

          let character = tc.draw_silent(hegel::one_of!(
            generators::integers::<u8>()
              .min_value(b' ')
              .max_value(b'~')
              .map(char::from),
            generators::sampled_from(
              ['é', 'λ', 'ж', '漢', '語', '한'].as_slice()
            ),
          ));

          let character = if width(character) > limit - used {
            'a'
          } else {
            character
          };

          cells.push((character, pen));
          used += width(character);
        }

        cells
      })
      .collect()
  }

  fn lines(grid: &Grid) -> Vec<Vec<u8>> {
    let mut pen = Pen::default();

    grid
      .iter()
      .map(|cells| {
        let mut line = Vec::new();

        for &(character, next) in cells {
          if next != pen {
            line.extend(b"\x1b[0");

            if next.bold {
              line.extend(b";1");
            }

            if let Some(color) = next.foreground {
              line.extend(format!(";3{color}").bytes());
            }

            if let Some(color) = next.background {
              line.extend(format!(";4{color}").bytes());
            }

            line.push(b'm');

            pen = next;
          }

          line.extend(character.to_string().bytes());
        }

        line
      })
      .collect()
  }

  fn rows(terminal: &vt100::Parser, columns: u16) -> Vec<String> {
    terminal.screen().rows(0, columns).collect()
  }

  fn width(character: char) -> u16 {
    if character < '\u{1100}' { 1 } else { 2 }
  }

  #[hegel::test]
  fn contents_are_restored(tc: TestCase) {
    let alternate = tc.draw(generators::booleans());

    let pane = Pane::draw(&tc, alternate);

    assert_grid(pane.terminal(&tc).screen(), &pane.visible, pane.columns);
  }

  #[hegel::test]
  fn cursor_is_restored(tc: TestCase) {
    let alternate = tc.draw(generators::booleans());

    let pane = Pane::draw(&tc, alternate);

    assert_eq!(
      pane.terminal(&tc).screen().cursor_position(),
      (pane.y, pane.x),
    );
  }

  #[hegel::test]
  fn dimensions_are_reported(tc: TestCase) {
    let alternate = tc.draw(generators::booleans());

    let pane = Pane::draw(&tc, alternate);

    let snapshot = pane.snapshot(&tc);

    assert_eq!(
      (snapshot.size.columns, snapshot.pane, snapshot.size.rows),
      (pane.columns, PaneId(pane.id), pane.rows),
    );
  }

  #[hegel::test]
  fn extreme_states_are_accepted(tc: TestCase) {
    let visible = tc.draw(generators::vecs(generators::binary()));
    let saved = tc.draw(generators::vecs(generators::binary()));

    let fields = (0..10 + MODES.len())
      .map(|_| tc.draw(generators::integers::<u16>()))
      .collect::<Vec<u16>>();

    let state = fields
      .iter()
      .enumerate()
      .map(|(index, field)| match index {
        0..6 | 8..10 => field.to_string(),
        _ => (field % 256).to_string(),
      })
      .collect::<Vec<String>>()
      .join(" ");

    assert_eq!(
      Snapshot::new(
        PaneId(0),
        &visible,
        &saved,
        state.as_bytes(),
        b"",
        &Tracker::default(),
      )
      .map(|snapshot| (snapshot.size.columns, snapshot.size.rows)),
      Some((fields[0], fields[1])),
    );
  }

  #[hegel::test]
  fn malformed_state_is_rejected(tc: TestCase) {
    let alternate = tc.draw(generators::booleans());

    let pane = Pane::draw(&tc, alternate);

    let fields = pane
      .state()
      .split(' ')
      .map(|field| field.as_bytes().to_vec())
      .collect::<Vec<Vec<u8>>>();

    let index =
      tc.draw(generators::integers::<usize>().max_value(fields.len() - 1));

    let fields = if tc.draw(generators::booleans()) {
      fields[..index].to_vec()
    } else {
      fields
        .iter()
        .enumerate()
        .map(|(position, field)| {
          if position == index {
            let max = if (8..10).contains(&position) {
              u32::MAX.into()
            } else {
              u16::MAX.into()
            };

            malformed_integer(&tc, max)
          } else {
            field.clone()
          }
        })
        .collect()
    };

    assert_eq!(
      Snapshot::new(
        PaneId(pane.id),
        &lines(&pane.visible),
        &lines(&pane.saved),
        &fields.join(&b' '),
        b"",
        &Tracker::default(),
      ),
      None,
    );
  }

  #[hegel::test]
  fn mode_sequences_are_emitted(tc: TestCase) {
    let alternate = tc.draw(generators::booleans());

    let pane = Pane::draw(&tc, alternate);

    let snapshot = pane.snapshot(&tc);

    for ((_, sequence), mode) in MODES.iter().zip(&pane.modes) {
      assert_eq!(
        snapshot
          .data
          .windows(sequence.len())
          .any(|window| window == *sequence),
        *mode,
      );
    }
  }

  #[hegel::test]
  fn modes_are_restored(tc: TestCase) {
    let alternate = tc.draw(generators::booleans());

    let pane = Pane::draw(&tc, alternate);

    let terminal = pane.terminal(&tc);

    let screen = terminal.screen();

    let encoding = if pane.mode(b"\x1b[?1006h") {
      vt100::MouseProtocolEncoding::Sgr
    } else if pane.mode(b"\x1b[?1005h") {
      vt100::MouseProtocolEncoding::Utf8
    } else {
      vt100::MouseProtocolEncoding::Default
    };

    let mouse = if pane.mode(b"\x1b[?1003h") {
      vt100::MouseProtocolMode::AnyMotion
    } else if pane.mode(b"\x1b[?1002h") {
      vt100::MouseProtocolMode::ButtonMotion
    } else if pane.mode(b"\x1b[?1000h") {
      vt100::MouseProtocolMode::PressRelease
    } else {
      vt100::MouseProtocolMode::None
    };

    assert_eq!(
      (
        screen.alternate_screen(),
        screen.application_cursor(),
        screen.application_keypad(),
        screen.bracketed_paste(),
        screen.hide_cursor(),
        screen.mouse_protocol_encoding(),
        screen.mouse_protocol_mode(),
      ),
      (
        pane.alternate,
        pane.mode(b"\x1b[?1h"),
        pane.mode(b"\x1b="),
        pane.mode(b"\x1b[?2004h"),
        pane.mode(b"\x1b[?25l"),
        encoding,
        mouse,
      ),
    );
  }

  #[hegel::test]
  fn origin_mode_is_restored(tc: TestCase) {
    let alternate = tc.draw(generators::booleans());

    let pane = Pane::draw(&tc, alternate);

    let mut terminal = pane.terminal(&tc);

    terminal.process(b"\x1b[1;1H");

    assert_eq!(
      terminal.screen().cursor_position(),
      (if pane.origin { pane.upper } else { 0 }, 0),
    );
  }

  #[test]
  fn rendering() {
    #[track_caller]
    fn case(
      visible: &[&[u8]],
      saved: &[&[u8]],
      state: &str,
      modes: &str,
      pending: &[u8],
      stream: &[u8],
      expected: &[u8],
    ) {
      let mut tracker = Tracker::default();

      tracker.feed(stream);

      let lines = |lines: &[&[u8]]| {
        lines
          .iter()
          .map(|line| line.to_vec())
          .collect::<Vec<Vec<u8>>>()
      };

      assert_eq!(
        Snapshot::new(
          PaneId(0),
          &lines(visible),
          &lines(saved),
          format!("{state}{}", modes.repeat(MODES.len())).as_bytes(),
          pending,
          &tracker,
        )
        .unwrap()
        .data
        .escape_ascii()
        .to_string(),
        expected.escape_ascii().to_string(),
      );
    }

    case(
      &[b"foo", b""],
      &[b""],
      "4 2 3 0 0 1 0 0 4294967295 4294967295",
      " 0",
      b"",
      b"",
      b"\x1bc\x1b)0\x1b[1;1Hfoo\x1b[1;2r\x1b[1;4H\x1b[m\x0f\x1b]8;;\x1b\\",
    );

    case(
      &[b"foo", b"a\tb"],
      &[b""],
      "10 2 10 1 0 1 0 0 4294967295 4294967295",
      " 0",
      b"",
      b"",
      b"\x1bc\x1b)0\x1b[1;1Hfoo\x1b[2;1Ha\tb\x1b[1;2r\
        \x1b[m\x0f\x1b]8;;\x1b\\\x1b[2;10H \x1b[m\x0f\x1b]8;;\x1b\\",
    );

    case(
      &[b"\t\xe6\xbc\xa2"],
      &[b""],
      "10 1 10 0 0 0 0 0 4294967295 4294967295",
      " 0",
      b"",
      b"",
      b"\x1bc\x1b)0\x1b[1;1H\t\xe6\xbc\xa2\x1b[1;1r\
        \x1b[m\x0f\x1b]8;;\x1b\\\x1b[1;1H\t\xe6\xbc\xa2\
        \x1b[m\x0f\x1b]8;;\x1b\\",
    );

    case(
      &[b"\x1b[1mfoo", b"bar"],
      &[b""],
      "3 2 3 1 0 1 0 0 4294967295 4294967295",
      " 0",
      b"",
      b"",
      b"\x1bc\x1b)0\x1b[1;1H\x1b[1mfoo\x1b[2;1Hbar\x1b[1;2r\
        \x1b[m\x0f\x1b]8;;\x1b\\\x1b[1m\x1b[2;1Hbar\
        \x1b[m\x0f\x1b]8;;\x1b\\",
    );

    case(
      &[b"", b"foo"],
      &[b"bar"],
      "4 2 1 1 1 1 1 1 2 0",
      " 1",
      b"\\033[3",
      b"\x1b[1m\x1b[?1049h\x1b[3m\xc3",
      b"\x1bc\x1b)0\x1b[1;1Hbar\x1b[1;3H\x1b[m\x0f\x1b]8;;\x1b\\\x1b[0;1m\x1b7\
        \x1b[?1049h\x1b[m\x0f\x1b]8;;\x1b\\\x1b[2;1Hfoo\x1b[2;2r\x1b[?6h\
        \x1b[1;2H\x1b[m\x0f\x1b]8;;\x1b\\\x1b[?2004h\x1b[?25l\x1b[4h\x1b[?1h\
        \x1b=\x1b[?1003h\x1b[?1002h\x1b[?1000h\x1b[?1005h\x1b[?1006h\x1b[?7l\
        \x1b[0;1;3m\x1b[3",
    );

    case(
      &[b"foo", b""],
      &[b""],
      "4 2 3 0 0 1 0 0 1 1",
      " 0",
      b"",
      b"\x1b[1m\x1b7\x1b[3m\xc3",
      b"\x1bc\x1b)0\x1b[1;1Hfoo\x1b[2;2H\x1b[m\x0f\x1b]8;;\x1b\\\x1b[0;1m\x1b7\
        \x1b[1;2r\x1b[1;4H\x1b[m\x0f\x1b]8;;\x1b\\\x1b[0;1;3m\xc3",
    );

    case(
      &[b"foo"],
      &[b"bar"],
      "4 1 3 0 0 0 0 1 4294967295 4294967295",
      " 0",
      b"",
      b"",
      b"\x1bc\x1b)0\x1b[1;1Hbar\x1b[?1049h\x1b[m\x0f\x1b]8;;\x1b\\\x1b[1;1Hfoo\
        \x1b[1;1r\x1b[1;4H\x1b[m\x0f\x1b]8;;\x1b\\",
    );
  }

  #[hegel::test]
  fn saved_contents_are_restored(tc: TestCase) {
    let pane = Pane::draw(&tc, true);

    let mut terminal = pane.terminal(&tc);

    terminal.process(b"\x1b[?1049l");

    assert_grid(terminal.screen(), &pane.saved, pane.columns);
  }

  #[hegel::test]
  fn saved_cursor_is_restored(tc: TestCase) {
    let alternate = tc.draw(generators::booleans());

    let pane = Pane {
      stream: b"\x1b[1m\x1b7\x1b[m".into(),
      ..Pane::draw(&tc, alternate)
    };

    let Some((x, y)) = pane.saved_cursor else {
      tc.reject();
    };

    let mut terminal = pane.terminal(&tc);

    terminal.process(b"\x1b[?1049l");

    let screen = terminal.screen();

    assert_eq!(
      (screen.cursor_position(), screen.attributes_formatted()),
      ((y, x), "\x1b[m\x1b[1m".into()),
    );
  }

  #[hegel::test]
  fn scroll_region_is_restored(tc: TestCase) {
    let alternate = tc.draw(generators::booleans());

    let pane = Pane::draw(&tc, alternate);

    let mut terminal = pane.terminal(&tc);

    let mut expected = rows(&terminal, pane.columns);

    expected.remove(pane.upper.into());
    expected.insert(pane.lower.into(), String::new());

    terminal
      .process(format!("\x1b[?6l\x1b[{};1H\n", pane.lower + 1).as_bytes());

    assert_eq!(rows(&terminal, pane.columns), expected);
  }

  #[hegel::test]
  fn sequences_are_split_from_text(tc: TestCase) {
    let count = tc.draw(generators::integers::<u8>().max_value(5));

    let mut line = Vec::new();
    let mut sequences = Vec::new();
    let mut characters = Vec::new();

    for _ in 0..count {
      let text = tc.draw(generators::text().exclude_characters("\x0e\x0f\x1b"));

      let sequence = tc.draw(generators::sampled_from(SEQUENCES));

      line.extend(text.bytes());
      line.extend(sequence);
      sequences.extend(sequence);
      characters.extend(text.bytes());
    }

    assert_eq!(Snapshot::split(&line), (sequences, characters));
  }

  #[hegel::test]
  fn stream_state_is_restored(tc: TestCase) {
    let alternate = tc.draw(generators::booleans());
    let pending = tc.draw(generators::binary());

    let stream = [
      tc.draw(generators::sampled_from(SEQUENCES)),
      tc.draw(generators::sampled_from(PARTIAL)),
    ]
    .concat();

    let pane = Pane {
      pending,
      stream,
      ..Pane::draw(&tc, alternate)
    };

    let tracker = pane.tracker();

    let expected = if pane.pending.is_empty() {
      [tracker.style().as_slice(), tracker.partial()].concat()
    } else {
      [tracker.style().as_slice(), &pane.pending].concat()
    };

    assert!(pane.snapshot(&tc).data.ends_with(&expected));
  }
}
