use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Turn {
  asks: Vec<String>,
  said: String,
  state: RunState,
}

impl Turn {
  pub(crate) fn asks(mut self, title: &str) -> Self {
    self.asks.push(title.into());
    self
  }

  pub(crate) fn completed(said: &str) -> Self {
    Self::stopped(said, StopReason::EndTurn)
  }

  pub(crate) fn failed(said: &str, message: &str) -> Self {
    Self::new(
      said,
      RunState::Failed {
        message: message.into(),
      },
    )
  }

  pub(crate) fn is_over(&self) -> bool {
    !self.state.is_active()
  }

  pub(crate) fn limited(message: &str, resets: &str) -> Self {
    Self::new(
      "",
      RunState::Limited {
        message: message.into(),
        resets: Some(resets.parse().unwrap()),
      },
    )
  }

  fn new(said: &str, state: RunState) -> Self {
    Self {
      asks: Vec::new(),
      said: said.into(),
      state,
    }
  }

  pub(crate) fn of(state: &State, id: RunId) -> Option<Self> {
    let run = state.runs().get(&id)?;

    Some(Self {
      asks: state
        .pending_approvals()
        .filter(|(_, approval)| run.session == Some(approval.session))
        .map(|(_, approval)| approval.title.clone())
        .collect(),
      said: run
        .transcript
        .items()
        .iter()
        .filter_map(|item| match item {
          Item::Message { text } => Some(text.as_str()),
          Item::Compaction { .. }
          | Item::Plan { .. }
          | Item::Retry(_)
          | Item::Thought { .. }
          | Item::ToolCall { .. } => None,
        })
        .collect::<Vec<&str>>()
        .join("\n"),
      state: run.state.clone(),
    })
  }

  pub(crate) fn running(said: &str) -> Self {
    Self::new(said, RunState::Running)
  }

  pub(crate) fn stopped(said: &str, stop_reason: StopReason) -> Self {
    Self::new(said, RunState::Completed { stop_reason })
  }
}
