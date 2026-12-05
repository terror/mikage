use super::*;

#[derive(Debug, PartialEq)]
pub enum Update {
  Notification(Notification),
  Panes(BTreeSet<PaneId>),
  Snapshot(Snapshot),
}
