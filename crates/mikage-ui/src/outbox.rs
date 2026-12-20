use super::*;

#[derive(Clone)]
pub(crate) struct Outbox {
  pub(crate) sender: mpsc::Sender<Message>,
  pub(crate) waker: Option<Waker>,
}

impl Outbox {
  pub(crate) fn send(&self, message: Message) {
    self.sender.send(message).ok();
    self.wake();
  }

  pub(crate) fn wake(&self) {
    if let Some(waker) = &self.waker {
      waker();
    }
  }
}
