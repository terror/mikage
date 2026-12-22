use super::*;

pub(crate) enum Work {
  Idle {
    notices: Vec<String>,
  },
  Prompted {
    answer: PromptFuture,
    turn: Turn<Permission>,
  },
  Woken {
    turn: Turn<Permission>,
  },
}

impl Work {
  pub(crate) async fn answer(&mut self) -> Result<Answer> {
    match self {
      Self::Idle { .. } | Self::Woken { .. } => future::pending().await,
      Self::Prompted { answer, .. } => answer.await,
    }
  }

  pub(crate) fn finish(&mut self) -> Option<Turn<Permission>> {
    match mem::take(self) {
      Self::Idle { .. } => None,
      Self::Prompted { turn, .. } | Self::Woken { turn } => Some(turn),
    }
  }

  pub(crate) fn turn(&self) -> Option<&Turn<Permission>> {
    match self {
      Self::Idle { .. } => None,
      Self::Prompted { turn, .. } | Self::Woken { turn } => Some(turn),
    }
  }

  pub(crate) fn turn_mut(&mut self) -> Option<&mut Turn<Permission>> {
    match self {
      Self::Idle { .. } => None,
      Self::Prompted { turn, .. } | Self::Woken { turn } => Some(turn),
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
