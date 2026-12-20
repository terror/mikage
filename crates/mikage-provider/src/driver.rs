use super::*;

pub trait Driver: Send + Sync + 'static {
  fn open(&self, request: OpenSession) -> BoxFuture<'_, Result<Opened>>;

  fn probe(&self, harness: &Harness) -> BoxFuture<'_, Probe>;

  fn sign_in(&self, harness: Harness, method: String) -> BoxFuture<'_, Result>;
}
