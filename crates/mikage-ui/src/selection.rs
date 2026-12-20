use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Selection {
  Automations,
  Inbox,
  None,
  Project(ProjectId),
  Thread(ThreadId),
}
