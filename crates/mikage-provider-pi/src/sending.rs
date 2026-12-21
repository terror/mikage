use super::*;

pub(crate) struct Sending {
  pub(crate) accepting: Accepting,
  pub(crate) state: SteerState,
}
