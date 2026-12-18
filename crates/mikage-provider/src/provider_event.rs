use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum ProviderEvent {
  Configured {
    options: Vec<ConfigOption>,
  },
  ItemDelta {
    event: AgentEvent,
  },
  RequestOpened {
    input: bool,
    options: Vec<ApprovalOption>,
    request: ApprovalId,
    title: String,
  },
  TurnEnded {
    outcome: TurnOutcome,
    run: RunId,
  },
}
