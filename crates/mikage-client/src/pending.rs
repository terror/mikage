use super::*;

type Reply = oneshot::Sender<Result<Response, String>>;

#[derive(Clone, Default)]
pub(crate) struct Pending(Arc<Mutex<Option<HashMap<u64, Reply>>>>);

impl Pending {
  pub(crate) fn close(&self) {
    self.0.lock().unwrap().take();
  }

  pub(crate) fn complete(&self, id: u64, result: Result<Response, String>) {
    let reply = self
      .0
      .lock()
      .unwrap()
      .as_mut()
      .and_then(|pending| pending.remove(&id));

    if let Some(reply) = reply {
      reply.send(result).ok();
    }
  }

  pub(crate) fn insert(
    &self,
    id: u64,
  ) -> Result<oneshot::Receiver<Result<Response, String>>> {
    let (sender, receiver) = oneshot::channel();

    self
      .0
      .lock()
      .unwrap()
      .as_mut()
      .context(error::ConnectionClosed)?
      .insert(id, sender);

    Ok(receiver)
  }

  pub(crate) fn open() -> Self {
    Self(Arc::new(Mutex::new(Some(HashMap::new()))))
  }
}
