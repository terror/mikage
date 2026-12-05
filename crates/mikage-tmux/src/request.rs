use super::*;

#[derive(Clone, Copy)]
pub(crate) enum Request {
  Panes,
  Snapshot(PaneId),
}
