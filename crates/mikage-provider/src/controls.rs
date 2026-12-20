use super::*;

pub struct Controls {
  pub interrupts: mpsc::UnboundedReceiver<RunId>,
  pub stop: oneshot::Receiver<()>,
  pub turns: mpsc::UnboundedReceiver<TurnInput>,
}
