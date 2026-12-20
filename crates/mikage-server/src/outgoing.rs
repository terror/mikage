use super::*;

pub(crate) enum Outgoing {
  Close,
  Message(ServerMessage),
}

impl Outgoing {
  pub(crate) fn error(id: u64, error: &impl Display) -> Self {
    Self::Message(ServerMessage::Error {
      id,
      message: error.to_string(),
    })
  }
}

impl From<ServerMessage> for Outgoing {
  fn from(message: ServerMessage) -> Self {
    Self::Message(message)
  }
}
