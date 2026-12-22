use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum ProviderEvent {
  Commands {
    commands: Vec<SlashCommand>,
  },
  Configured {
    options: Vec<ConfigOption>,
  },
  ItemDelta {
    event: AgentEvent,
    run: RunId,
  },
  Jobs {
    jobs: Vec<Job>,
  },
  Quota {
    quota: Quota,
  },
  RequestOpened {
    detail: ToolDetail,
    input: bool,
    options: Vec<ApprovalOption>,
    request: ApprovalId,
    run: RunId,
    title: String,
  },
  TurnEnded {
    outcome: TurnOutcome,
    run: RunId,
  },
  TurnStarted {
    notice: Option<String>,
    run: RunId,
  },
  TurnSteered {
    next: RunId,
    outcome: TurnOutcome,
    run: RunId,
  },
  Used {
    run: RunId,
    usage: Usage,
  },
}
