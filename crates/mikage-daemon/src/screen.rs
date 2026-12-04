use super::*;

#[derive(Debug, PartialEq)]
pub(crate) struct Screen {
  cursor: (u16, u16),
  rows: Vec<String>,
  pub(crate) size: Size,
}

impl Screen {
  pub(crate) fn capture(server: &TestServer) -> Self {
    let state = String::from_utf8(server.output(&[
      "display-message",
      "-p",
      "-t",
      "%0",
      "#{pane_width}x#{pane_height} #{cursor_y} #{cursor_x}",
    ]))
    .unwrap();

    let [size, row, column] = state
      .split_whitespace()
      .collect::<Vec<&str>>()
      .try_into()
      .unwrap();

    Self {
      cursor: (row.parse().unwrap(), column.parse().unwrap()),
      rows: String::from_utf8(server.output(&[
        "capture-pane",
        "-p",
        "-t",
        "%0",
      ]))
      .unwrap()
      .lines()
      .map(|row| row.trim_end().into())
      .collect(),
      size: size.parse().unwrap(),
    }
  }
}

impl From<&vt100::Screen> for Screen {
  fn from(screen: &vt100::Screen) -> Self {
    let (rows, columns) = screen.size();

    let size = Size {
      columns: columns.get(),
      rows: rows.get(),
    };

    Self {
      cursor: screen.cursor_position(),
      rows: screen
        .rows(0, size.columns)
        .map(|row| row.trim_end().into())
        .collect(),
      size,
    }
  }
}
