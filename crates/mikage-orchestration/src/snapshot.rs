use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Snapshot {
  pub(crate) changes: Vec<FileChange>,
  pub(crate) dirty: bool,
  pub(crate) tree: String,
}
