#[derive(Default)]
pub(crate) struct Tally {
  pub(crate) dropped: usize,
}

impl vt100::Callbacks for Tally {
  fn on_scroll(&mut self, _: vt100::capture::RowContents<'_>, alternate: bool) {
    if !alternate {
      self.dropped += 1;
    }
  }
}
