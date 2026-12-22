use super::*;

#[derive(Debug)]
pub struct Pending<T>(Arc<Mutex<Option<Waiting<T>>>>);

impl<T> Pending<T> {
  pub fn close(&self) {
    self.0.lock().unwrap().take();
  }

  pub fn complete(&self, id: i64, response: T) {
    if let Some(sender) = self.remove(id) {
      sender.send(response).ok();
    }
  }

  pub fn register(&self) -> Option<(i64, oneshot::Receiver<T>)> {
    let mut waiting = self.0.lock().unwrap();

    let waiting = waiting.as_mut()?;

    let id = waiting.next;

    waiting.next += 1;

    let (sender, receiver) = oneshot::channel();

    waiting.senders.insert(id, sender);

    Some((id, receiver))
  }

  pub fn remove(&self, id: i64) -> Option<oneshot::Sender<T>> {
    self.0.lock().unwrap().as_mut()?.senders.remove(&id)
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
      senders: HashMap::new(),
    }))))
  }
}
