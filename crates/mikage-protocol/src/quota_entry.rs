use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct QuotaEntry {
  pub at: Timestamp,
  pub quota: Quota,
}
