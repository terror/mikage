use super::*;

#[derive(Debug, Default)]
pub(crate) struct AddProvider {
  pub(crate) base: Option<HarnessName>,
  pub(crate) id: TextEdit,
  pub(crate) instance: Instance,
  pub(crate) step: AddStep,
}

impl AddProvider {
  pub(crate) fn template(&self, builtins: &[HarnessInfo]) -> HarnessInfo {
    let name = self
      .id
      .text
      .trim()
      .parse::<HarnessName>()
      .unwrap_or_else(|_| "new".parse().unwrap());

    self
      .base
      .as_ref()
      .and_then(|base| builtins.iter().find(|info| info.name == *base))
      .map_or_else(
        || HarnessInfo::local(name.clone()),
        |base| HarnessInfo {
          base: Some(base.name.clone()),
          builtin: false,
          name: name.clone(),
          ..base.clone()
        },
      )
  }
}
