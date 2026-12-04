use super::*;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SessionId(pub u32);

impl Display for SessionId {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "${}", self.0)
  }
}
