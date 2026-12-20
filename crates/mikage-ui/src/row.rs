use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Row {
  Project {
    collapsed: bool,
    hidden: Vec<Status>,
    id: ProjectId,
  },
  Thread(ThreadId, Status),
}
