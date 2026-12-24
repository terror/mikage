use super::*;

#[derive(Debug, Default)]
pub(crate) struct ProviderSettings {
  instance: Slot<HarnessName, Instance>,
  selected: Option<HarnessName>,
}

impl ProviderSettings {
  pub(crate) fn deselect(&mut self) {
    self.selected = None;
  }

  pub(crate) fn discard(&mut self) {
    self.instance.clear();
  }

  pub(crate) fn edit(
    &mut self,
    harness: &HarnessName,
    instance: impl FnOnce() -> Instance,
  ) -> &mut Instance {
    self.instance.entry(harness.clone(), instance)
  }

  pub(crate) fn instance(&self, harness: &HarnessName) -> Option<&Instance> {
    self.instance.get(harness)
  }

  pub(crate) fn put(&mut self, harness: HarnessName, instance: Instance) {
    self.instance.set(harness, instance);
  }

  pub(crate) fn select(&mut self, harness: HarnessName) {
    if self.selected.as_ref() != Some(&harness) {
      self.discard();
    }

    self.selected = Some(harness);
  }

  pub(crate) fn selected<'a>(
    &self,
    harnesses: &'a [HarnessInfo],
  ) -> Option<&'a HarnessInfo> {
    self
      .selected
      .as_ref()
      .and_then(|selected| harnesses.iter().find(|info| info.name == *selected))
      .or_else(|| harnesses.first())
  }

  pub(crate) fn settle(
    &mut self,
    harnesses: &[HarnessInfo],
    command: &Command,
    refusal: Option<&str>,
  ) -> Settled {
    self
      .selected(harnesses)
      .and_then(|info| self.instance.get_mut(&info.name))
      .map_or(Settled::NotMine, |instance| {
        instance.settle(command, refusal)
      })
  }

  pub(crate) fn take(&mut self) -> Option<(HarnessName, Instance)> {
    self.instance.take()
  }
}
