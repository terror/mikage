use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Capabilities(BTreeSet<Capability>);

impl Capabilities {
  pub fn contains(&self, capability: Capability) -> bool {
    self.0.contains(&capability)
  }
}

impl FromIterator<Capability> for Capabilities {
  fn from_iter<T: IntoIterator<Item = Capability>>(iter: T) -> Self {
    Self(iter.into_iter().collect())
  }
}
