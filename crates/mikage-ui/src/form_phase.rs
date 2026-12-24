use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum FormPhase {
  #[default]
  Editing,
  Refused(String),
  Sent(Outcome),
}

impl FormPhase {
  pub(crate) fn dismiss(&mut self) -> Option<String> {
    match mem::take(self) {
      Self::Editing => None,
      Self::Refused(refusal) => Some(refusal),
      sent @ Self::Sent(_) => {
        *self = sent;
        None
      }
    }
  }

  pub(crate) fn editable(&self) -> bool {
    match self {
      Self::Editing | Self::Refused(_) => true,
      Self::Sent(_) => false,
    }
  }

  pub(crate) fn refusal(&self) -> Option<&str> {
    match self {
      Self::Editing | Self::Sent(_) => None,
      Self::Refused(refusal) => Some(refusal),
    }
  }

  pub(crate) fn sent(&self) -> Option<&Command> {
    match self {
      Self::Editing | Self::Refused(_) => None,
      Self::Sent(outcome) => outcome.command(),
    }
  }

  pub(crate) fn settle(
    &mut self,
    command: &Command,
    refusal: Option<&str>,
  ) -> Settled {
    let Self::Sent(outcome) = self else {
      return Settled::NotMine;
    };

    if !outcome.settle(command, refusal) {
      return Settled::NotMine;
    }

    if !outcome.finished() {
      return Settled::Stay;
    }

    match outcome.report() {
      Some(refusal) => {
        *self = Self::Refused(refusal);
        Settled::Stay
      }
      None => Settled::Close,
    }
  }
}
