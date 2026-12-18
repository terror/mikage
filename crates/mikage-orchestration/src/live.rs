use super::*;

pub(crate) struct Live {
  pub(crate) handoff: Option<String>,
  pub(crate) session: Arc<dyn Session>,
  pub(crate) supervisor: JoinHandle<()>,
}
