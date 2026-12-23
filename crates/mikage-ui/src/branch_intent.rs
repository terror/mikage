#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum BranchIntent {
  Commit,
  Create,
  Switch,
}
