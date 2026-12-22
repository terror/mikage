use super::*;

#[derive(Debug)]
pub struct Pending<T>(Arc<Mutex<Option<Waiting<T>>>>);

impl<T> Pending<T> {
  pub fn close(&self) {
    self.0.lock().unwrap().take();
  }

  pub fn register(&self, waiter: T) -> Option<i64> {
    let mut waiting = self.0.lock().unwrap();

    let waiting = waiting.as_mut()?;

    let id = waiting.next;

    waiting.next += 1;

    waiting.waiters.insert(id, waiter);

    Some(id)
  }

  pub fn remove(&self, id: i64) -> Option<T> {
    self.0.lock().unwrap().as_mut()?.waiters.remove(&id)
  }
}

impl<T> Clone for Pending<T> {
  fn clone(&self) -> Self {
    Self(self.0.clone())
  }
}

impl<T> Default for Pending<T> {
  fn default() -> Self {
    Self(Arc::new(Mutex::new(Some(Waiting {
      next: 0,
      waiters: HashMap::new(),
    }))))
  }
}
