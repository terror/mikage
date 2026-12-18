use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Update {
  pub event: AgentEvent,
  pub run: RunId,
  pub session: SessionId,
}
