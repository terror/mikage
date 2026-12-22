use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Resume {
  pub cost: Option<Cost>,
  pub native: String,
}
