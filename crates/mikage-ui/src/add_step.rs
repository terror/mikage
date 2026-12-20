#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum AddStep {
  Config,
  Identity,
  #[default]
  Provider,
}
