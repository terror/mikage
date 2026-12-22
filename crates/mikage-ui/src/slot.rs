#[derive(Debug, PartialEq)]
pub(crate) struct Slot<K, V>(Option<(K, V)>);

impl<K, V> Default for Slot<K, V> {
  fn default() -> Self {
    Self(None)
  }
}

impl<K: PartialEq, V> Slot<K, V> {
  pub(crate) fn clear(&mut self) {
    self.0 = None;
  }

  pub(crate) fn get(&self, key: &K) -> Option<&V> {
    self
      .0
      .as_ref()
      .filter(|(held, _)| held == key)
      .map(|(_, value)| value)
  }

  pub(crate) fn set(&mut self, key: K, value: V) {
    self.0 = Some((key, value));
  }
}
