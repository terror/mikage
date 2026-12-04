use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Claim {
  pub(crate) connection: ConnectionId,
  pub(crate) size: Size,
  pub(crate) window: WindowId,
}
