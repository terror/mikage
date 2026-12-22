use super::*;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
pub struct Open {
  pub paused: bool,
  pub pinned: bool,
  pub snoozed: Option<Timestamp>,
}
