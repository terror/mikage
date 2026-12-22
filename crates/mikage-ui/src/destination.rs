use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Destination {
  #[default]
  Latest,
  Project(ProjectId),
  Scratch,
}
