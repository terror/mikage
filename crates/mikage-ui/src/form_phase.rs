use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum FormPhase {
  #[default]
  Editing,
  Refused(String),
  Sent(Command),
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
    self.sent().is_none()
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
      Self::Sent(command) => Some(command),
    }
  }

  pub(crate) fn settle(
    &mut self,
    command: &Command,
    refusal: Option<&str>,
  ) -> Settled {
    if self.sent() != Some(command) {
      return Settled::NotMine;
    }

    match refusal {
      Some(refusal) => {
        *self = Self::Refused(refusal.into());
        Settled::Stay
      }
      None => Settled::Close,
    }
  }
}
