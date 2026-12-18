use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Task {
  pub state: TaskState,
  pub title: String,
}
