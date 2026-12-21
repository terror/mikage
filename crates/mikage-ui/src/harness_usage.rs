use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct HarnessUsage {
  pub(crate) harness: HarnessName,
  pub(crate) sessions: usize,
  pub(crate) total: UsageTotal,
}
