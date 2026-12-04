use super::*;

#[derive(
  Clone,
  Copy,
  Debug,
  Deserialize,
  Eq,
  Hash,
  Ord,
  PartialEq,
  PartialOrd,
  Serialize,
)]
#[cfg_attr(test, derive(DefaultGenerator))]
pub struct PaneId(pub u32);

impl Display for PaneId {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "%{}", self.0)
  }
}
