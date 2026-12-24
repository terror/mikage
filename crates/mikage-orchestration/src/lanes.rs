use {super::*, tokio::sync::MutexGuard};

#[derive(Default)]
pub(crate) struct Lanes {
  clone: tokio::sync::Mutex<()>,
  text: tokio::sync::Mutex<()>,
}

impl Lanes {
  pub(crate) async fn enter(&self, lane: Lane) -> Option<MutexGuard<'_, ()>> {
    match lane {
      Lane::Clone => Some(self.clone.lock().await),
      Lane::Text => Some(self.text.lock().await),
      Lane::Thread(_) => None,
    }
  }
}
