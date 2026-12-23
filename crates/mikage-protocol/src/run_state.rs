use super::*;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum RunState {
  Cancelled,
  Completed {
    stop_reason: StopReason,
  },
  Failed {
    message: String,
  },
  Limited {
    message: String,
    resets: Option<Timestamp>,
  },
  Queued,
  Running,
}

impl RunState {
  pub fn is_active(&self) -> bool {
    matches!(self, Self::Queued | Self::Running)
  }
}
