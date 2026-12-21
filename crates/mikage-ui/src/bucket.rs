use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Bucket {
  pub(crate) start: i64,
  pub(crate) totals: BTreeMap<HarnessName, UsageTotal>,
}

impl Bucket {
  pub(crate) fn value(&self, metric: Metric) -> f64 {
    self.totals.values().map(|total| metric.value(total)).sum()
  }
}
