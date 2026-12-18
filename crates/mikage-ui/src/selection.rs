use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Selection {
  None,
  Now,
  Project(ProjectId),
  Thread(ThreadId),
}
