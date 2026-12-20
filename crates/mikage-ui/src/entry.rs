use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Entry {
  Action(Action),
  Appearance(Appearance),
  Create,
  Project(ProjectId),
  Scope(Option<ProjectId>),
  Scratch,
  Setting(Pane),
  Snooze(Timestamp),
  Thread(ThreadId, Status),
}
