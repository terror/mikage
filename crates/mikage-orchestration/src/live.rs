use super::*;

pub(crate) struct Live {
  pub(crate) cancels: mpsc::UnboundedSender<RunId>,
  pub(crate) prompts: mpsc::UnboundedSender<Prompt>,
  pub(crate) stop: oneshot::Sender<()>,
  pub(crate) supervisor: JoinHandle<()>,
}
