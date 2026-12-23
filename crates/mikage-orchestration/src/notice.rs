use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum Notice {
  Event(Record),
  SetupTail(SetupTail),
  Update(Update),
}
