use super::*;

pub(crate) trait Remote: Send + Sync {
  fn address(&self) -> String;

  fn request(&self, request: Request, outbox: Outbox);
}
