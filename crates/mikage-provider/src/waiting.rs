use super::*;

#[derive(Debug)]
pub(crate) struct Waiting<T> {
  pub(crate) next: i64,
  pub(crate) waiters: HashMap<i64, T>,
}
