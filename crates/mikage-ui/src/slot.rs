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

  pub(crate) fn entry(&mut self, key: K, value: impl FnOnce() -> V) -> &mut V {
    let held = self.0.take().filter(|(held, _)| *held == key);

    &mut self.0.insert(held.unwrap_or_else(|| (key, value()))).1
  }

  pub(crate) fn get(&self, key: &K) -> Option<&V> {
    self
      .0
      .as_ref()
      .filter(|(held, _)| held == key)
      .map(|(_, value)| value)
  }

  pub(crate) fn get_mut(&mut self, key: &K) -> Option<&mut V> {
    self
      .0
      .as_mut()
      .filter(|(held, _)| held == key)
      .map(|(_, value)| value)
  }

  pub(crate) fn set(&mut self, key: K, value: V) {
    self.0 = Some((key, value));
  }

  pub(crate) fn take(&mut self, key: &K) -> Option<V> {
    self
      .0
      .take_if(|(held, _)| held == key)
      .map(|(_, value)| value)
  }
}
