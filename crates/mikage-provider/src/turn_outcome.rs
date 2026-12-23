use super::*;

#[derive(Clone, Debug, PartialEq)]
pub enum TurnOutcome {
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
}

impl TurnOutcome {
  pub fn cancelled() -> Self {
    Self::Completed {
      stop_reason: StopReason::Cancelled,
    }
  }

  pub fn ended() -> Self {
    Self::Completed {
      stop_reason: StopReason::EndTurn,
    }
  }

  pub fn failed(error: &dyn std::error::Error) -> Self {
    Self::Failed {
      message: ErrorChain(error).to_string(),
    }
  }

  pub fn session_ended() -> Self {
    Self::Failed {
      message: "session ended".into(),
    }
  }
}
