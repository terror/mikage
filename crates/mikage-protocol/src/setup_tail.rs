use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct SetupTail {
  pub lines: Vec<String>,
  pub thread: ThreadId,
}
