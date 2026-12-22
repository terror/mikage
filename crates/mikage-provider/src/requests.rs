use super::*;

#[derive(Debug)]
pub struct Requests<R>(Arc<Mutex<HashMap<ApprovalId, R>>>);

impl<R> Requests<R> {
  pub(crate) fn drain(&self) -> Vec<R> {
    mem::take(&mut *self.0.lock().unwrap())
      .into_values()
      .collect()
  }

  pub(crate) fn insert(&self, id: ApprovalId, request: R) {
    self.0.lock().unwrap().insert(id, request);
  }

  pub fn take(&self, id: ApprovalId) -> Result<R> {
    self
      .0
      .lock()
      .unwrap()
      .remove(&id)
      .context(error::RequestNotOpen { request: id })
  }
}

impl<R> Clone for Requests<R> {
  fn clone(&self) -> Self {
    Self(self.0.clone())
  }
}

impl<R> Default for Requests<R> {
  fn default() -> Self {
    Self(Arc::default())
  }
}
