use super::*;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
pub struct Open {
  pub pinned: bool,
  pub queue: QueueState,
  pub snoozed: Option<Timestamp>,
}
