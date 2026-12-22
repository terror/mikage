use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Delivery {
  Acknowledged,
  Queued { run: RunId },
  Undelivered,
}
