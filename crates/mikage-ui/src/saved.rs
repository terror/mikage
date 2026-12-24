use super::*;

pub(crate) struct Saved<T> {
  path: Utf8PathBuf,
  value: T,
}

impl<T: Clone + ConfigFile + PartialEq> Saved<T> {
  pub(crate) fn load(path: Utf8PathBuf, base: &T) -> Result<Self> {
    let value = T::load(&path, base)?.unwrap_or_else(|| base.clone());

    Ok(Self { path, value })
  }

  pub(crate) fn path(&self) -> &Utf8Path {
    &self.path
  }

  pub(crate) fn save(&mut self, value: &T) -> Result {
    if self.value == *value {
      return Ok(());
    }

    self.value.clone_from(value);

    value.save(&self.path)
  }

  pub(crate) fn value(&self) -> &T {
    &self.value
  }
}
