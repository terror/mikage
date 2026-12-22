use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Peek {
  pub(crate) run: RunId,
  pub(crate) tick: RunId,
}
