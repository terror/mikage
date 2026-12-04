use super::*;

#[derive(Debug, PartialEq)]
pub enum Update {
  Notification(Notification),
  Snapshot(Snapshot),
}
