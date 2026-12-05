use super::*;

#[derive(Clone, Debug)]
pub(crate) struct Seal(pub(crate) String);

impl Seal {
  pub(crate) fn new() -> Self {
    Self(format!("mikage-{:016x}", RandomState::new().hash_one(())))
  }
}

impl Display for Seal {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    write!(f, "{}", self.0)
  }
}

impl PartialEq<[u8]> for Seal {
  fn eq(&self, line: &[u8]) -> bool {
    self.0.as_bytes() == line
  }
}
