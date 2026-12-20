use super::*;

#[derive(Debug)]
pub struct Subscription {
  pub notices: broadcast::Receiver<Notice>,
  pub records: Vec<Record>,
  pub tails: Vec<Tail>,
}
