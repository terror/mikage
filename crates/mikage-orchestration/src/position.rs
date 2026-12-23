use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Position {
  pub(crate) branch: Option<String>,
  pub(crate) head: Option<String>,
  pub(crate) index: Option<SystemTime>,
}
