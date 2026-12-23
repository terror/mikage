use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Entry {
  Action(Action),
  Appearance(Appearance),
  Create,
  CustomSnooze,
  File(String),
  Message(Mention),
  Project(ProjectId),
  Scope(Option<ProjectId>),
  Scratch,
  Setting(Pane),
  Snooze(Timestamp),
  Source(ProjectSource),
  Theme(String, Option<Tone>),
  Thread(ThreadId, Status),
}
