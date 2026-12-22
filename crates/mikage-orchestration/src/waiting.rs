use super::*;

pub(crate) struct Waiting<'a> {
  waiter: Waiter,
  waiters: &'a Mutex<Vec<Waiter>>,
}

impl<'a> Waiting<'a> {
  pub(crate) fn new(waiter: Waiter, waiters: &'a Mutex<Vec<Waiter>>) -> Self {
    waiters.lock().unwrap().push(waiter);

    Self { waiter, waiters }
  }
}

impl Drop for Waiting<'_> {
  fn drop(&mut self) {
    let mut waiters = self.waiters.lock().unwrap();

    if let Some(index) =
      waiters.iter().position(|waiter| *waiter == self.waiter)
    {
      waiters.swap_remove(index);
    }
  }
}
