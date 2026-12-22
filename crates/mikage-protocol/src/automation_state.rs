use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AutomationState {
  Active { next: Option<Timestamp> },
  Paused,
}
