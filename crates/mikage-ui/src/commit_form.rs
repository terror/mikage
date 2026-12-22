use super::*;

pub(crate) struct CommitForm {
  pub(crate) message: TextEdit,
  pub(crate) phase: FormPhase,
  pub(crate) publish: Publish,
}

impl CommitForm {
  pub(crate) fn message_mut(&mut self) -> Option<&mut TextEdit> {
    match self.phase {
      FormPhase::Editing => Some(&mut self.message),
      FormPhase::Sent => None,
    }
  }

  pub(crate) fn new(publish: Publish) -> Self {
    Self {
      message: TextEdit::default(),
      phase: FormPhase::Editing,
      publish,
    }
  }
}
