use super::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Commit {
  pub enqueue: Vec<Enqueue>,
  pub events: Vec<Event>,
  pub receipt: Option<Receipt>,
  pub settle: Option<Settle>,
}
