use super::*;

pub(crate) struct Current {
  pub(crate) accepting: Option<Accepting>,
  pub(crate) last: TurnOutcome,
  pub(crate) steering: VecDeque<RunId>,
  pub(crate) turn: Turn<(String, Dialog)>,
}

impl Current {
  pub(crate) fn new(
    turn: Turn<(String, Dialog)>,
    accepting: Option<Accepting>,
  ) -> Self {
    Self {
      accepting,
      last: TurnOutcome::ended(),
      steering: VecDeque::new(),
      turn,
    }
  }
}
