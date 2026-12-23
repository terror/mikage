use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Notification {
  Event(Record),
  SetupTail(SetupTail),
  Tail(Tail),
  Update(Update),
}
