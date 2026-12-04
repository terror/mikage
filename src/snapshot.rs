use super::*;

const MODES: &[(&str, &[u8])] = &[
  ("?bracket_paste_flag,1,0", b"\x1b[?2004h"),
  ("?cursor_flag,0,1", b"\x1b[?25l"),
  ("?insert_flag,1,0", b"\x1b[4h"),
  ("?keypad_cursor_flag,1,0", b"\x1b[?1h"),
  ("?keypad_flag,1,0", b"\x1b="),
  ("?mouse_all_flag,1,0", b"\x1b[?1003h"),
  ("?mouse_button_flag,1,0", b"\x1b[?1002h"),
  ("?mouse_sgr_flag,1,0", b"\x1b[?1006h"),
  ("?mouse_standard_flag,1,0", b"\x1b[?1000h"),
  ("?mouse_utf8_flag,1,0", b"\x1b[?1005h"),
  ("?wrap_flag,0,1", b"\x1b[?7l"),
];

#[derive(Debug, PartialEq)]
pub struct Snapshot {
  pub columns: u16,
  pub data: Vec<u8>,
  pub pane: PaneId,
  pub rows: u16,
}

impl Snapshot {
  pub(crate) fn commands(pane: PaneId) -> [String; 6] {
    let format = MODES.iter().fold(
      String::from(
        "#{pane_width} #{pane_height} #{cursor_x} #{cursor_y} \
         #{scroll_region_upper} #{scroll_region_lower} #{?origin_flag,1,0} \
         #{?alternate_on,1,0} #{?alternate_on,#{alternate_saved_x},0} \
         #{?alternate_on,#{alternate_saved_y},0}",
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

  fn draw(data: &mut Vec<u8>, lines: &[Vec<u8>], skip: Option<usize>) {
    for (row, line) in lines.iter().enumerate() {
      if line.is_empty() || skip == Some(row) {
        continue;
      }

      data.extend(format!("\x1b[{};1H", row + 1).bytes());
      data.extend(line);
      data.extend(b"\x1b[m");
    }
  }

  pub(crate) fn new(
    pane: PaneId,
    visible: &[Vec<u8>],
    saved: &[Vec<u8>],
    state: &[u8],
    pending: &[u8],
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
    let saved_x = fields.integer::<u16>()?;
    let saved_y = fields.integer::<u16>()?;

    let mut data = b"\x1bc".to_vec();

    if alternate {
      Self::draw(&mut data, saved, None);

      data.extend(
        format!("\x1b[{};{}H\x1b[?1049h", saved_y + 1, saved_x + 1).bytes(),
      );
    }

    let wrapped = x >= columns;

    Self::draw(&mut data, visible, wrapped.then_some(y.into()));

    data.extend(format!("\x1b[{};{}r", upper + 1, lower + 1).bytes());

    if origin {
      data.extend(b"\x1b[?6h");
    }

    let row = if origin { y.saturating_sub(upper) } else { y } + 1;

    if wrapped {
      data.extend(format!("\x1b[{row};1H").bytes());
      data.extend(visible.get(usize::from(y))?);
      data.extend(b"\x1b[m");
    } else {
      data.extend(format!("\x1b[{row};{}H", x + 1).bytes());
    }

    for (_, sequence) in MODES {
      if fields.integer::<u8>()? == 1 {
        data.extend(*sequence);
      }
    }

    data.extend(unescape(pending)?);

    Some(Self {
      columns,
      data,
      pane,
      rows,
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn rendering() {
    #[track_caller]
    fn case(
      visible: &[&[u8]],
      saved: &[&[u8]],
      state: &str,
      modes: &str,
      pending: &[u8],
      expected: &[u8],
    ) {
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
        )
        .unwrap()
        .data,
        expected,
      );
    }

    case(
      &[b"foo", b""],
      &[b""],
      "4 2 3 0 0 1 0 0 0 0",
      " 0",
      b"",
      b"\x1bc\x1b[1;1Hfoo\x1b[m\x1b[1;2r\x1b[1;4H",
    );

    case(
      &[b"foo", b""],
      &[b""],
      "3 2 3 0 0 1 0 0 0 0",
      " 0",
      b"",
      b"\x1bc\x1b[1;2r\x1b[1;1Hfoo\x1b[m",
    );

    case(
      &[b"", b"foo"],
      &[b"bar"],
      "4 2 1 1 1 1 1 1 2 0",
      " 1",
      b"\\033[3",
      b"\x1bc\x1b[1;1Hbar\x1b[m\x1b[1;3H\x1b[?1049h\x1b[2;1Hfoo\x1b[m\
        \x1b[2;2r\x1b[?6h\x1b[1;2H\x1b[?2004h\x1b[?25l\x1b[4h\x1b[?1h\
        \x1b=\x1b[?1003h\x1b[?1002h\x1b[?1006h\x1b[?1000h\x1b[?1005h\
        \x1b[?7l\x1b[3",
    );
  }

  #[test]
  fn truncated() {
    assert_eq!(
      Snapshot::new(PaneId(0), &[], &[], b"4 2 3 0 0 1 0 0 0 0", b""),
      None,
    );
  }
}
