use super::*;

#[derive(Default)]
pub(crate) struct Sessions(Mutex<HashMap<SessionId, Live>>);

impl Sessions {
  pub(crate) fn contains(&self, id: SessionId) -> bool {
    self.0.lock().unwrap().contains_key(&id)
  }

  pub(crate) fn get(&self, id: SessionId) -> Option<Arc<dyn Session>> {
    Some(self.0.lock().unwrap().get(&id)?.session.clone())
  }

  pub(crate) fn remove(&self, id: SessionId) -> Option<Live> {
    self.0.lock().unwrap().remove(&id)
  }

  pub(crate) fn start(
    &self,
    id: SessionId,
    session: Arc<dyn Session>,
    supervise: impl Future<Output = ()> + Send + 'static,
    record: impl FnOnce() -> Result,
  ) -> Result {
    let mut sessions = self.0.lock().unwrap();

    record()?;

    sessions.insert(
      id,
      Live {
        session,
        supervisor: tokio::spawn(supervise),
      },
    );

    Ok(())
  }
}
