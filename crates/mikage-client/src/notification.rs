use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Notification {
  Event(Record),
  Update(Update),
}
