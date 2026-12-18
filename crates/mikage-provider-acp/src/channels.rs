use super::*;

pub(crate) struct Channels {
  pub(crate) interrupts: mpsc::UnboundedReceiver<RunId>,
  pub(crate) stop: oneshot::Receiver<()>,
  pub(crate) turns: mpsc::UnboundedReceiver<TurnInput>,
}
