use super::*;

#[derive(Debug, PartialEq)]
pub(crate) enum Step {
  Idle,
  Message(ServerMessage),
  Request,
}
