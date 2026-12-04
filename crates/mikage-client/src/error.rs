use super::*;

#[derive(Debug, Snafu)]
#[snafu(context(suffix(false)), visibility(pub(crate)))]
pub enum Error {
  #[snafu(display(
    "output for pane {pane} starts at offset {received} but offset \
     {expected} was expected"
  ))]
  Offset {
    backtrace: Option<Backtrace>,
    expected: u64,
    pane: PaneId,
    received: u64,
  },
  #[snafu(transparent)]
  Protocol { source: mikage_protocol::Error },
}
