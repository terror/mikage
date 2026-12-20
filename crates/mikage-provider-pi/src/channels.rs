use super::*;

pub(crate) struct Channels {
  pub(crate) interrupts: mpsc::UnboundedReceiver<RunId>,
  pub(crate) records: mpsc::UnboundedReceiver<Record>,
  pub(crate) steers: mpsc::UnboundedReceiver<(RunId, TurnInput)>,
  pub(crate) stop: oneshot::Receiver<()>,
  pub(crate) turns: mpsc::UnboundedReceiver<TurnInput>,
}
