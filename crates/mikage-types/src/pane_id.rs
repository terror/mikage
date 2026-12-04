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
pub struct PaneId(pub u32);

impl PaneId {
  const SIGIL: char = '%';
}

impl Display for PaneId {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}{}", Self::SIGIL, self.0)
  }
}

impl FromStr for PaneId {
  type Err = Error;

  fn from_str(s: &str) -> Result<Self> {
    identifier(Self::SIGIL, s).map(Self)
  }
}
