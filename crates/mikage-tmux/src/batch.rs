use super::*;

pub(crate) struct Batch {
  pub(crate) error: Option<Error>,
  pub(crate) marker: Vec<u8>,
  pub(crate) outputs: Vec<Output>,
  pub(crate) request: Option<Request>,
  pub(crate) sender: oneshot::Sender<Reply>,
}
