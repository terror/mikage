use super::*;

pub(crate) enum Work {
  Idle { notices: Vec<String> },
  Prompted { answer: PromptFuture, run: RunId },
  Woken { run: RunId },
}

impl Work {
  pub(crate) async fn answer(&mut self) -> Result<Answer> {
    match self {
      Self::Idle { .. } | Self::Woken { .. } => future::pending().await,
      Self::Prompted { answer, .. } => answer.await,
    }
  }

  pub(crate) fn run(&self) -> Option<RunId> {
    match self {
      Self::Idle { .. } => None,
      Self::Prompted { run, .. } | Self::Woken { run } => Some(*run),
    }
  }
}

impl Default for Work {
  fn default() -> Self {
    Self::Idle {
      notices: Vec::new(),
    }
  }
}
