use super::*;

#[cfg(not(target_arch = "wasm32"))]
use ghostty_vt::{
  Event,
  screen::{CellContentTag, CellWide, GridRef},
  style::StyleColor,
  terminal::{PointCoordinate, PointSpace, ScrollViewport},
};

#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct Vt {
  dropped: usize,
  terminal: ghostty_vt::Terminal,
}

#[cfg(not(target_arch = "wasm32"))]
impl Vt {
  const SCROLLBACK: usize = 1000;

  pub(crate) fn alternate(&self) -> bool {
    self
      .terminal
      .active_screen()
      .is_ok_and(|screen| screen == ghostty_vt::screen::Screen::Alternate)
  }

  pub(crate) fn application_cursor(&self) -> bool {
    self.mode(ghostty_vt::terminal::Mode::DECCKM)
  }

  pub(crate) fn bottom(&mut self) {
    self.terminal.scroll_viewport(ScrollViewport::Bottom);
  }

  pub(crate) fn bracketed_paste(&self) -> bool {
    self.mode(ghostty_vt::terminal::Mode::BRACKETED_PASTE)
  }

  pub(crate) fn cell(&self, line: usize, col: u16) -> Option<Cell> {
    let grid = self.grid(line, col)?;

    let cell = grid.cell().ok()?;

    let style = if cell.has_styling().ok()? {
      Some(grid.style().ok()?)
    } else {
      None
    };

    let bg = match cell.content_tag().ok()? {
      CellContentTag::BgColorPalette => {
        Some(Ink::Indexed(cell.bg_color_palette().ok()?.0))
      }
      CellContentTag::BgColorRgb => {
        let rgb = cell.bg_color_rgb().ok()?;
        Some(Ink::Rgb(rgb.r, rgb.g, rgb.b))
      }
      CellContentTag::Codepoint | CellContentTag::CodepointGrapheme => {
        style.and_then(|style| Self::ink(style.bg_color))
      }
    };

    let text = if cell.has_text().ok()? {
      let mut graphemes = ['\0'; 32];
      let length = grid.graphemes(&mut graphemes).unwrap_or(0);
      graphemes[..length].iter().collect()
    } else {
      String::new()
    };

    Some(Cell {
      bg,
      bold: style.is_some_and(|style| style.bold),
      dim: style.is_some_and(|style| style.faint),
      fg: style.and_then(|style| Self::ink(style.fg_color)),
      inverse: style.is_some_and(|style| style.inverse),
      italic: style.is_some_and(|style| style.italic),
      spacer: matches!(cell.wide().ok()?, CellWide::SpacerTail),
      text,
      underline: style.is_some_and(|style| {
        style.underline != ghostty_vt::style::Underline::None
      }),
    })
  }

  pub(crate) fn cursor(&self) -> (u16, u16) {
    (
      self.terminal.cursor_y().unwrap_or_default(),
      self.terminal.cursor_x().unwrap_or_default(),
    )
  }

  pub(crate) fn cursor_visible(&self) -> bool {
    self.terminal.is_cursor_visible().unwrap_or_default()
  }

  pub(crate) fn first(&self) -> usize {
    self.dropped
  }

  fn grid(&self, line: usize, col: u16) -> Option<GridRef<'_>> {
    let y = u32::try_from(line.checked_sub(self.dropped)?).ok()?;

    self
      .terminal
      .grid_ref(ghostty_vt::terminal::Point::Screen(PointCoordinate {
        x: col,
        y,
      }))
      .ok()
  }

  pub(crate) fn history(&self) -> usize {
    self.terminal.scrollback_rows().unwrap_or_default()
  }

  fn ink(color: StyleColor) -> Option<Ink> {
    match color {
      StyleColor::None => None,
      StyleColor::Palette(index) => Some(Ink::Indexed(index.0)),
      StyleColor::Rgb(rgb) => Some(Ink::Rgb(rgb.r, rgb.g, rgb.b)),
    }
  }

  pub(crate) fn lines(&self) -> usize {
    self.dropped + self.terminal.total_rows().unwrap_or_default()
  }

  fn mode(&self, mode: ghostty_vt::terminal::Mode) -> bool {
    self.terminal.mode(mode).unwrap_or_default()
  }

  pub(crate) fn new() -> Self {
    let mut terminal =
      ghostty_vt::Terminal::new(ghostty_vt::TerminalOptions::default())
        .unwrap();

    terminal
      .set_scrollback_max_lines(Some(Self::SCROLLBACK))
      .unwrap();

    Self {
      dropped: 0,
      terminal,
    }
  }

  pub(crate) fn process(&mut self, bytes: &[u8]) -> Vec<u8> {
    let primary = !self.alternate();

    let rows = self.size().0 - 1;

    let last = self.history() + usize::from(rows);

    let anchor = self
      .terminal
      .track_grid_ref(ghostty_vt::terminal::Point::Active(PointCoordinate {
        x: 0,
        y: rows.into(),
      }))
      .ok();

    self.terminal.vt_write(bytes);

    if primary && let Some(anchor) = anchor {
      self.dropped += match anchor.point(PointSpace::Screen) {
        Ok(Some(point)) => last.saturating_sub(point.y as usize),
        _ => last + 1,
      };
    }

    self
      .terminal
      .events()
      .filter_map(|event| match event {
        Event::PtyWrite(bytes) => Some(bytes),
        _ => None,
      })
      .flatten()
      .collect()
  }

  pub(crate) fn resize(&mut self, rows: u16, cols: u16, cell: f32) {
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let (width, height) =
      (cell.round() as u32, Terminal::CELL_HEIGHT.round() as u32);

    self.terminal.resize(cols, rows, width, height).ok();
  }

  pub(crate) fn scroll(&mut self, lines: isize) {
    self.terminal.scroll_viewport(ScrollViewport::Delta(-lines));
  }

  pub(crate) fn scrollback(&self) -> usize {
    let offset = self.terminal.scrollbar().map_or(0, |scrollbar| {
      usize::try_from(scrollbar.offset).unwrap_or(0)
    });

    self.history().saturating_sub(offset)
  }

  pub(crate) fn set_scrollback(&mut self, offset: usize) {
    let history = self.history();

    self.terminal.scroll_viewport(if offset == 0 {
      ScrollViewport::Bottom
    } else {
      ScrollViewport::Row(history - offset.min(history))
    });
  }

  pub(crate) fn size(&self) -> (u16, u16) {
    (
      self.terminal.rows().unwrap_or(1),
      self.terminal.cols().unwrap_or(1),
    )
  }

  pub(crate) fn top(&self) -> usize {
    self.dropped + self.history() - self.scrollback()
  }

  pub(crate) fn uri(&self, line: usize, col: u16) -> Option<String> {
    let grid = self.grid(line, col)?;

    if !grid.cell().ok()?.has_hyperlink().ok()? {
      return None;
    }

    let mut uri = vec![0; 4096];

    let length = grid.hyperlink_uri(&mut uri).ok()?;

    uri.truncate(length);

    String::from_utf8(uri).ok()
  }

  pub(crate) fn wrapped(&self, line: usize) -> bool {
    self
      .grid(line, 0)
      .and_then(|grid| grid.row().ok())
      .is_some_and(|row| row.is_wrapped().unwrap_or_default())
  }
}

#[cfg(target_arch = "wasm32")]
pub(crate) struct Vt {
  size: (u16, u16),
}

#[cfg(target_arch = "wasm32")]
#[expect(clippy::unused_self)]
impl Vt {
  pub(crate) fn alternate(&self) -> bool {
    false
  }

  pub(crate) fn application_cursor(&self) -> bool {
    false
  }

  pub(crate) fn bottom(&mut self) {}

  pub(crate) fn bracketed_paste(&self) -> bool {
    false
  }

  pub(crate) fn cell(&self, _: usize, _: u16) -> Option<Cell> {
    None
  }

  pub(crate) fn cursor(&self) -> (u16, u16) {
    (0, 0)
  }

  pub(crate) fn cursor_visible(&self) -> bool {
    true
  }

  pub(crate) fn first(&self) -> usize {
    0
  }

  pub(crate) fn lines(&self) -> usize {
    usize::from(self.size.0)
  }

  pub(crate) fn new() -> Self {
    Self { size: (24, 80) }
  }

  pub(crate) fn process(&mut self, _: &[u8]) -> Vec<u8> {
    Vec::new()
  }

  pub(crate) fn resize(&mut self, rows: u16, cols: u16, _: f32) {
    self.size = (rows, cols);
  }

  pub(crate) fn scroll(&mut self, _: isize) {}

  pub(crate) fn scrollback(&self) -> usize {
    0
  }

  pub(crate) fn set_scrollback(&mut self, _: usize) {}

  pub(crate) fn size(&self) -> (u16, u16) {
    self.size
  }

  pub(crate) fn top(&self) -> usize {
    0
  }

  pub(crate) fn uri(&self, _: usize, _: u16) -> Option<String> {
    None
  }

  pub(crate) fn wrapped(&self, _: usize) -> bool {
    false
  }
}
