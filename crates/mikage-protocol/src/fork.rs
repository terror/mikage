use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Fork {
  pub runs: Vec<RunId>,
  pub thread: ThreadId,
}
