use super::*;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PaneId(pub u32);

impl Display for PaneId {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "%{}", self.0)
  }
}
