use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Rebind {
  Conflict {
    action: Action,
    binding: Binding,
    holder: Action,
  },
  Listening(Action),
  Refused {
    action: Action,
    refusal: Refusal,
  },
}

impl Rebind {
  pub(crate) fn action(self) -> Action {
    match self {
      Self::Conflict { action, .. }
      | Self::Listening(action)
      | Self::Refused { action, .. } => action,
    }
  }
}
