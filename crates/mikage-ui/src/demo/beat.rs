use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Beat {
  Ask(String),
  Change(Vec<FileDiff>),
  Complete,
  Update(AgentEvent),
}
