use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Entry {
  Action(Action),
  Create,
  Project(ProjectId),
  Thread(ThreadId, Status),
}
