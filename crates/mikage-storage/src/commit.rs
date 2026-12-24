use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Commit {
  pub enqueue: Vec<Enqueue>,
  pub events: Vec<Event>,
  pub receipt: Option<Receipt>,
  pub settle: Option<EffectId>,
}

impl Commit {
  #[must_use]
  pub fn and(self, other: Self) -> Self {
    Self {
      enqueue: [self.enqueue, other.enqueue].concat(),
      events: [self.events, other.events].concat(),
      receipt: self.receipt.or(other.receipt),
      settle: self.settle.or(other.settle),
    }
  }

  #[must_use]
  pub fn effect(mut self, effect: Enqueue) -> Self {
    self.enqueue.push(effect);
    self
  }

  #[must_use]
  pub fn effects(mut self, effects: impl IntoIterator<Item = Enqueue>) -> Self {
    self.enqueue.extend(effects);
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
    self.receipt = Some(Receipt::new(command, response));
    self
  }

  #[must_use]
  pub fn settle(mut self, effect: EffectId) -> Self {
    self.settle = Some(effect);
    self
  }
}
