use super::*;

type Sender = oneshot::Sender<Response<Value>>;

#[derive(Clone, Default)]
pub(crate) struct Pending(Arc<Mutex<Option<HashMap<i64, Sender>>>>);

impl Pending {
  pub(crate) fn close(&self) {
    self.0.lock().unwrap().take();
  }

  pub(crate) fn complete(&self, id: i64, response: Response<Value>) {
    if let Some(sender) = self
      .0
      .lock()
      .unwrap()
      .as_mut()
      .and_then(|requests| requests.remove(&id))
    {
      sender.send(response).ok();
    }
  }

  pub(crate) fn new() -> Self {
    Self(Arc::new(Mutex::new(Some(HashMap::new()))))
  }

  pub(crate) fn register(
    &self,
    id: i64,
  ) -> Option<oneshot::Receiver<Response<Value>>> {
    let (sender, receiver) = oneshot::channel();

    self.0.lock().unwrap().as_mut()?.insert(id, sender);

    Some(receiver)
  }

  pub(crate) fn remove(&self, id: i64) {
    if let Some(requests) = self.0.lock().unwrap().as_mut() {
      requests.remove(&id);
    }
  }
}
