use super::*;

pub(crate) enum Outgoing {
  Close,
  Message(ServerMessage),
}
