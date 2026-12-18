use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum ProviderEvent {
  ItemDelta {
    event: AgentEvent,
  },
  RequestOpened {
    options: Vec<ApprovalOption>,
    request: ApprovalId,
    title: String,
  },
  TurnEnded {
    outcome: TurnOutcome,
    run: RunId,
  },
}
