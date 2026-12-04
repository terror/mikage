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
#[cfg_attr(feature = "hegeltest", derive(DefaultGenerator))]
pub struct SessionId(pub u32);

impl SessionId {
  const SIGIL: char = '$';
}

impl Display for SessionId {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}{}", Self::SIGIL, self.0)
  }
}

impl FromStr for SessionId {
  type Err = Error;

  fn from_str(s: &str) -> Result<Self> {
    identifier(Self::SIGIL, s).map(Self)
  }
}
