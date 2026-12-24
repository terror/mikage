use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SessionState {
  Ended { at: Option<Timestamp> },
  Running,
}
