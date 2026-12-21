use super::*;

pub struct Inbox {
  kept: VecDeque<Incoming>,
  receiver: mpsc::UnboundedReceiver<Incoming>,
}

impl Inbox {
  pub(crate) fn new(receiver: mpsc::UnboundedReceiver<Incoming>) -> Self {
    Self {
      kept: VecDeque::new(),
      receiver,
    }
  }

  pub async fn recv(&mut self) -> Option<Incoming> {
    match self.kept.pop_front() {
      Some(incoming) => Some(incoming),
      None => self.receiver.recv().await,
    }
  }

  pub fn skip_history(&mut self) {
    while let Ok(incoming) = self.receiver.try_recv() {
      if incoming.outlives_history() {
        self.kept.push_back(incoming);
      }
    }
  }
}
