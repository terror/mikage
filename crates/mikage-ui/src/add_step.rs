use super::*;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) enum AddStep {
  Config(HarnessName),
  Identity,
  #[default]
  Provider,
}
