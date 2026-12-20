use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Commit {
  pub enqueue: Vec<Enqueue>,
  pub events: Vec<Event>,
  pub receipt: Option<Receipt>,
  pub settle: Option<Settle>,
}

impl Commit {
  #[must_use]
  pub fn enqueue(
    mut self,
    command: CommandId,
    thread: ThreadId,
    effect: &impl Serialize,
  ) -> Self {
    self.enqueue.push(Enqueue {
      command,
      effect: serde_json::to_string(effect).unwrap(),
      thread: Some(thread),
    });
    self
  }

  #[must_use]
  pub fn event(mut self, event: Event) -> Self {
    self.events.push(event);
    self
  }

  #[must_use]
  pub fn events(mut self, events: impl IntoIterator<Item = Event>) -> Self {
    self.events.extend(events);
    self
  }

  #[must_use]
  pub fn new() -> Self {
    Self::default()
  }

  #[must_use]
  pub fn receipt(mut self, command: CommandId, response: &Response) -> Self {
    self.receipt = Some(Receipt {
      command,
      response: serde_json::to_string(response).unwrap(),
    });
    self
  }

  #[must_use]
  pub fn settle(mut self, settle: Settle) -> Self {
    self.settle = Some(settle);
    self
  }
}
