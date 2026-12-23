use super::*;

#[derive(Debug)]
pub struct Subscription {
  pub notices: broadcast::Receiver<Notice>,
  pub records: Vec<Record>,
  pub setups: Vec<SetupTail>,
  pub tails: Vec<Tail>,
}
