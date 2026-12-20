use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Beat {
  Ask(String),
  Change(Vec<FileDiff>),
  Complete,
  Schedule {
    prompt: String,
    schedule: Schedule,
    title: String,
  },
  Title(String),
  Update(AgentEvent),
}
