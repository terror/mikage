use super::*;

pub trait Driver: Send + Sync + 'static {
  fn open(&self, request: OpenSession) -> BoxFuture<'_, Result<Opened>>;
}
