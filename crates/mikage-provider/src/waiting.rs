use super::*;

#[derive(Debug)]
pub(crate) struct Waiting<T> {
  pub(crate) next: i64,
  pub(crate) senders: HashMap<i64, oneshot::Sender<T>>,
}
