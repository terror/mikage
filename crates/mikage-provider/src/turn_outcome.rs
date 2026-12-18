use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum TurnOutcome {
  Completed { stop_reason: StopReason },
  Failed { message: String },
}
