use super::*;

pub(crate) struct Batch {
  pub(crate) count: usize,
  pub(crate) outputs: Vec<Output>,
  pub(crate) sender: oneshot::Sender<Reply>,
  pub(crate) snapshot: Option<PaneId>,
}
