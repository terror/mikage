use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SteerState {
  Queued,
  Sent(RunId),
  Withdrawn,
}
