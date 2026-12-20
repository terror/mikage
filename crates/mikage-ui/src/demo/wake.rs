use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Wake {
  pub(crate) delay: u64,
  pub(crate) run: RunId,
}
