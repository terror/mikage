use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Shelf {
  Active,
  Settled,
  Snoozed,
}

impl Shelf {
  pub(crate) fn of(thread: &Thread) -> Option<Self> {
    if thread.archived {
      None
    } else if thread.state == ThreadState::Closed {
      Some(Self::Settled)
    } else if thread.snoozed.is_some() {
      Some(Self::Snoozed)
    } else {
      Some(Self::Active)
    }
  }
}
