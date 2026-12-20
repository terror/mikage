use super::*;

pub(crate) struct Channels {
  pub(crate) events: mpsc::UnboundedSender<ProviderEvent>,
  pub(crate) interrupts: mpsc::UnboundedReceiver<RunId>,
  pub(crate) stop: oneshot::Receiver<()>,
  pub(crate) turns: mpsc::UnboundedReceiver<TurnInput>,
}
