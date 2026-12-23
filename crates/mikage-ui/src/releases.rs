use super::*;

pub(crate) trait Releases: Send + Sync {
  fn latest(&self, outbox: Outbox);
}
