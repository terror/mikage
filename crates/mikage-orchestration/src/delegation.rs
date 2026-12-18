use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Delegation {
  pub harness: HarnessName,
  pub parent: ThreadId,
  pub prompt: String,
  pub title: String,
  pub workspace: Workspace,
}
