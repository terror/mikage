use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Lifetime {
  For(i64),
  Until(ApprovalId),
}

impl Lifetime {
  pub(crate) const BRIEF: Self = Self::For(8_000);
}
