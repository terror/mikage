use super::*;

#[derive(Default)]
pub(crate) struct Sessions(Mutex<HashMap<SessionId, Live>>);

impl Sessions {
  pub(crate) async fn configure(
    &self,
    id: SessionId,
  ) -> Option<(OwnedMutexGuard<()>, Arc<dyn Session>)> {
    let Live {
      configuring,
      session,
    } = self.0.lock().unwrap().get(&id).cloned()?;

    Some((configuring.lock_owned().await, session))
  }

  pub(crate) fn contains(&self, id: SessionId) -> bool {
    self.0.lock().unwrap().contains_key(&id)
  }

  pub(crate) fn get(&self, id: SessionId) -> Option<Arc<dyn Session>> {
    self
      .0
      .lock()
      .unwrap()
      .get(&id)
      .map(|live| live.session.clone())
  }

  pub(crate) fn remove(&self, id: SessionId) -> Option<Arc<dyn Session>> {
    self.0.lock().unwrap().remove(&id).map(|live| live.session)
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
        configuring: Arc::default(),
        session,
      },
    );

    tokio::spawn(supervise);

    Ok(())
  }
}
