use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Host {
  Composer,
  Details,
  Hero,
  Picker(Selection),
}
