use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Source {
  Files(Vec<FileDiff>),
  NoTurns,
  Remote(DiffScope),
}
