#[derive(Clone, Debug, PartialEq)]
pub(crate) enum BranchChoice {
  Create(String),
  Current(String),
  Exists(String),
  Name,
  Occupied(String),
  Switch(String),
}
