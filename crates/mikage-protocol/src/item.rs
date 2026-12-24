use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, VariantNames)]
#[serde(rename_all = "kebab-case", tag = "type")]
#[strum(serialize_all = "kebab-case")]
pub enum Item {
  Compaction {
    id: String,
    state: CompactionState,
  },
  Message {
    text: String,
  },
  Plan {
    entries: Vec<PlanEntry>,
  },
  Retry(Retry),
  Thought {
    text: String,
  },
  ToolCall {
    #[serde(default, skip_serializing_if = "ToolDetail::is_empty")]
    detail: ToolDetail,
    id: String,
    status: ToolCallStatus,
    title: String,
  },
}

impl Item {
  pub(crate) fn settle(&mut self) {
    match self {
      Self::Compaction { state, .. } => {
        if *state == CompactionState::Running {
          *state = CompactionState::Stopped;
        }
      }
      Self::Retry(retry) => {
        if retry.retrying() {
          retry.state = RetryState::Stopped;
        }
      }
      Self::Message { .. }
      | Self::Plan { .. }
      | Self::Thought { .. }
      | Self::ToolCall { .. } => {}
    }
  }

  pub(crate) fn settled(&self) -> bool {
    match self {
      Self::Compaction { state, .. } => *state != CompactionState::Running,
      Self::Retry(retry) => !retry.retrying(),
      Self::Message { .. }
      | Self::Plan { .. }
      | Self::Thought { .. }
      | Self::ToolCall { .. } => true,
    }
  }
}
