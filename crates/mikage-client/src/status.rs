use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Status {
  Mismatch(Skew),
  Offline,
  Online,
}
