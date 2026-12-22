use super::*;

#[derive(Debug, Default, PartialEq)]
pub(crate) struct Choices {
  config: BTreeMap<HarnessName, BTreeMap<String, String>>,
  harness: Option<HarnessName>,
}

impl Choices {
  pub(crate) fn choose(&mut self, harness: HarnessName) {
    self.config.clear();
    self.harness = Some(harness);
  }

  pub(crate) fn config(
    &self,
    harness: &HarnessName,
  ) -> BTreeMap<String, String> {
    self.config.get(harness).cloned().unwrap_or_default()
  }

  pub(crate) fn configure(
    &mut self,
    harness: HarnessName,
    option: String,
    value: String,
  ) {
    self
      .config
      .entry(harness)
      .or_default()
      .insert(option, value);
  }

  pub(crate) fn harness(&self) -> Option<&HarnessName> {
    self.harness.as_ref()
  }
}
