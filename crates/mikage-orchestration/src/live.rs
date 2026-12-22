use super::*;

#[derive(Clone)]
pub(crate) struct Live {
  pub(crate) configuring: Arc<tokio::sync::Mutex<()>>,
  pub(crate) session: Arc<dyn Session>,
}
