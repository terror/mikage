use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) enum Rail {
  #[default]
  Active,
  Favorites,
  Harness(HarnessName),
}
