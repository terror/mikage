use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Notification {
  Event(Record),
  Tail(Tail),
  Update(Update),
}
