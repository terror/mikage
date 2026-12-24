use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Timed<T> {
  until: i64,
  value: T,
}

impl<T> Timed<T> {
  pub(crate) fn and_then<U>(
    self,
    f: impl FnOnce(T) -> Option<U>,
  ) -> Option<Timed<U>> {
    let Self { until, value } = self;

    f(value).map(|value| Timed { until, value })
  }

  pub(crate) fn expire(
    timed: &mut Option<Self>,
    now: i64,
    tx: &mut Tx,
  ) -> bool {
    let Some(Self { until, .. }) = timed else {
      return false;
    };

    let left = *until - now;

    if left > 0 {
      tx.wake_after(Duration::from_millis(left.unsigned_abs()));
      return false;
    }

    *timed = None;

    true
  }

  pub(crate) fn get(&self, now: i64) -> Option<&T> {
    (now < self.until).then_some(&self.value)
  }

  pub(crate) fn into_value(self) -> T {
    self.value
  }

  pub(crate) fn new(value: T, now: i64, duration: i64) -> Self {
    Self {
      until: now + duration,
      value,
    }
  }

  pub(crate) fn until(&self) -> i64 {
    self.until
  }

  pub(crate) fn value(&self) -> &T {
    &self.value
  }
}
