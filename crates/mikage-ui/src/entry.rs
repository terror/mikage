use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Entry {
  Action(Action),
  Appearance(Appearance),
  Create,
  Project(ProjectId),
  Scratch,
  Setting(Pane),
  Thread(ThreadId, Status),
}
