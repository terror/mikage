use super::*;

pub(crate) struct Live {
  pub(crate) client: Client,
  pub(crate) session: v1::SessionId,
  pub(crate) stop: oneshot::Sender<()>,
  pub(crate) supervisor: JoinHandle<()>,
}
