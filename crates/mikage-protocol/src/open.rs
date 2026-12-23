use super::*;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
pub struct Open {
  pub pinned: bool,
  pub queue: QueueState,
  pub returned: bool,
  pub snoozed: Option<Timestamp>,
}
