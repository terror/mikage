use super::*;

pub(crate) struct Canned(pub(crate) Option<Version>);

impl Releases for Canned {
  fn latest(&self, outbox: Outbox) {
    outbox.send(Message::Latest(self.0));
  }
}
