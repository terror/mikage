use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Selection {
  Automations,
  Inbox,
  None,
  Project(ProjectId),
  Thread(ThreadId),
}

impl Selection {
  pub(crate) fn name(self) -> &'static str {
    match self {
      Self::Automations => "automations",
      Self::Inbox => "inbox",
      Self::None => "none",
      Self::Project(_) => "project",
      Self::Thread(_) => "thread",
    }
  }
}
