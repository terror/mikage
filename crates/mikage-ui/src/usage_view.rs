use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct UsageView {
  pub(crate) breakdown: Breakdown,
  pub(crate) filter: Visibility,
  pub(crate) hidden: BTreeSet<HarnessName>,
  pub(crate) limits: Visibility,
  pub(crate) metric: Metric,
  pub(crate) period: Period,
}

impl Default for UsageView {
  fn default() -> Self {
    Self {
      breakdown: Breakdown::Model,
      filter: Visibility::Hidden,
      hidden: BTreeSet::new(),
      limits: Visibility::Shown,
      metric: Metric::Cost,
      period: Period::Month,
    }
  }
}
