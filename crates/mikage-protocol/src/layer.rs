use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Layer {
  pub config: BTreeMap<HarnessName, BTreeMap<String, String>>,
  pub harness: Option<HarnessName>,
  pub reprobe: Option<NonZeroU32>,
}

impl Layer {
  pub(crate) fn set(&mut self, setting: &Setting) {
    match setting {
      Setting::Config {
        harness,
        option,
        value: Some(value),
      } => {
        self
          .config
          .entry(harness.clone())
          .or_default()
          .insert(option.clone(), value.clone());
      }
      Setting::Config {
        harness,
        option,
        value: None,
      } => {
        if let Some(config) = self.config.get_mut(harness) {
          config.remove(option);
        }
      }
      Setting::Harness { value } => self.harness.clone_from(value),
      Setting::Reprobe { minutes } => self.reprobe = *minutes,
    }
  }
}
