use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Selection {
  None,
  Project(ProjectId),
  Thread(ThreadId),
}
