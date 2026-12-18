use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Enqueue {
  pub command: CommandId,
  pub effect: String,
  pub thread: Option<ThreadId>,
}
