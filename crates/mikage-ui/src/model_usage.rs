use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ModelUsage {
  pub(crate) harness: HarnessName,
  pub(crate) model: String,
  pub(crate) total: UsageTotal,
}
