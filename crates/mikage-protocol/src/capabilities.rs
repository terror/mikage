use super::*;

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Capabilities(BTreeSet<Capability>);

impl Capabilities {
  #[must_use]
  pub fn contains(&self, capability: Capability) -> bool {
    self.0.contains(&capability)
  }
}

impl FromIterator<Capability> for Capabilities {
  fn from_iter<T: IntoIterator<Item = Capability>>(iter: T) -> Self {
    Self(iter.into_iter().collect())
  }
}

impl IntoIterator for Capabilities {
  type IntoIter = std::collections::btree_set::IntoIter<Capability>;

  type Item = Capability;

  fn into_iter(self) -> Self::IntoIter {
    self.0.into_iter()
  }
}
