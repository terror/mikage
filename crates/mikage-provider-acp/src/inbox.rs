use super::*;

pub struct Inbox(pub(crate) mpsc::UnboundedReceiver<Incoming>);

impl Inbox {
  pub fn drain(&mut self) {
    while self.0.try_recv().is_ok() {}
  }

  pub async fn recv(&mut self) -> Option<Incoming> {
    self.0.recv().await
  }
}
