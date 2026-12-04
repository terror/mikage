use super::*;

#[derive(Debug, PartialEq)]
pub enum Event {
  Block(Block),
  Notification(Notification),
}
