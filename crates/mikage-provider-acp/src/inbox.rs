use super::*;

pub struct Inbox(pub(crate) mpsc::UnboundedReceiver<Incoming>);

impl Inbox {
  pub async fn recv(&mut self) -> Option<Incoming> {
    self.0.recv().await
  }
}
