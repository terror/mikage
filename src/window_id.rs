use super::*;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct WindowId(pub u32);

impl Display for WindowId {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "@{}", self.0)
  }
}
