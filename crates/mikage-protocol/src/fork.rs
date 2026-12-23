use super::*;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Fork {
  pub runs: Vec<RunId>,
  pub side: bool,
  pub thread: ThreadId,
}
