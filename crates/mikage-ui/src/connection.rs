use super::*;

pub(crate) enum Connection {
  Booting(Boot),
  Live(Arc<dyn Remote>),
  Offline { notice: Visibility, reason: Reason },
  Pending,
  Unreachable,
}

impl Connection {
  pub(crate) fn remote(&self) -> Option<&dyn Remote> {
    match self {
      Self::Booting(_)
      | Self::Offline { .. }
      | Self::Pending
      | Self::Unreachable => None,
      Self::Live(remote) => Some(&**remote),
    }
  }
}
