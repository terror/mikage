use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum TaskState {
  Ended {
    delivery: Delivery,
    outcome: TaskOutcome,
  },
  Running,
}
