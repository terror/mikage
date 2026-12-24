use super::*;

pub(crate) struct Saved<T> {
  path: Utf8PathBuf,
  unsaved: Option<Timed<T>>,
  value: T,
}

impl<T: Clone + ConfigFile + PartialEq> Saved<T> {
  pub(crate) const DEBOUNCE: i64 = 300;

  pub(crate) fn defer(&mut self, value: &T, now: i64) -> bool {
    self.unsaved = if self.value == *value {
      None
    } else {
      self
        .unsaved
        .take()
        .filter(|unsaved| unsaved.value() == value)
        .or_else(|| Some(Timed::new(value.clone(), now, Self::DEBOUNCE)))
        .filter(|unsaved| unsaved.get(now).is_some())
    };

    self.unsaved.is_some()
  }

  pub(crate) fn load(path: Utf8PathBuf, base: &T) -> Result<Self> {
    let value = T::load(&path, base)?.unwrap_or_else(|| base.clone());

    Ok(Self {
      path,
      unsaved: None,
      value,
    })
  }

  pub(crate) fn path(&self) -> &Utf8Path {
    &self.path
  }

  pub(crate) fn save(&mut self, value: &T) -> Result {
    self.unsaved = None;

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

#[cfg(test)]
mod tests {
  use {super::*, tempfile::TempDir};

  #[test]
  fn save() {
    let dir = TempDir::new().unwrap();

    let dir = Utf8Path::from_path(dir.path()).unwrap();

    let path = dir.join("foo");

    let mut preferences = Preferences::default();

    let mut saved = Saved::load(path.clone(), &preferences).unwrap();

    std::fs::create_dir(&path).unwrap();

    for wrap in [!preferences.wrap, preferences.wrap] {
      preferences.wrap = wrap;

      assert_eq!(
        saved.save(&preferences).unwrap_err().to_string(),
        format!("failed to write settings `{path}`"),
      );

      saved.save(&preferences).unwrap();
    }
  }
}
