use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum RunState {
  Completed { stop_reason: StopReason },
  Failed { message: String },
  Running,
}
