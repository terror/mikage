use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Hit {
  pub(crate) opens: Vec<String>,
  pub(crate) spot: Spot,
}
