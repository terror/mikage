use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Lane {
  Clone,
  Text,
  Thread(ThreadId),
}

impl Lane {
  pub(crate) fn thread(self) -> Option<ThreadId> {
    match self {
      Self::Clone | Self::Text => None,
      Self::Thread(thread) => Some(thread),
    }
  }
}
