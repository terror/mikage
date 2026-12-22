use super::*;

pub(crate) struct Models<'a> {
  pub(crate) folds: bool,
  pub(crate) shown: Vec<(&'a HarnessName, &'a ConfigOption, &'a ConfigValue)>,
}
