use super::*;

pub(crate) struct Channels {
  pub(crate) cancels: mpsc::UnboundedReceiver<RunId>,
  pub(crate) prompts: mpsc::UnboundedReceiver<Prompt>,
  pub(crate) stop: oneshot::Receiver<()>,
}
