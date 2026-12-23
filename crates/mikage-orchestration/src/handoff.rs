use super::*;

#[derive(Serialize)]
pub(crate) struct Handoff<'a> {
  pub(crate) side: bool,
  pub(crate) turns: Vec<HandoffTurn<'a>>,
}

impl Template for Handoff<'_> {
  const NAME: &'static str = "handoff.txt";
}
