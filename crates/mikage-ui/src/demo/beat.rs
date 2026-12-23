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
  Suggest(String),
  Summary(String),
  Title(String),
  Update(AgentEvent),
}
