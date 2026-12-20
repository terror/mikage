use super::*;

pub(crate) struct Vt {
  size: Grid,
}

#[expect(clippy::unused_self)]
impl Vt {
  const SIZE: Grid = Grid { cols: 80, rows: 24 };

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
    usize::from(self.size.rows)
  }

  pub(crate) fn new() -> Self {
    Self { size: Self::SIZE }
  }

  pub(crate) fn process(&mut self, _: &[u8]) -> Vec<u8> {
    Vec::new()
  }

  pub(crate) fn resize(&mut self, grid: Grid, _: f32) {
    self.size = grid;
  }

  pub(crate) fn scroll(&mut self, _: isize) {}

  pub(crate) fn scrollback(&self) -> usize {
    0
  }

  pub(crate) fn set_scrollback(&mut self, _: usize) {}

  pub(crate) fn size(&self) -> Grid {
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
