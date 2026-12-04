use super::*;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[cfg_attr(test, derive(DefaultGenerator))]
pub struct Size {
  pub columns: u16,
  pub rows: u16,
}
