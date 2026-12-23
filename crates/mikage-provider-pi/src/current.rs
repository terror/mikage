use super::*;

pub(crate) struct Current {
  pub(crate) accepting: Option<Accepting>,
  pub(crate) history: Option<String>,
  pub(crate) last: TurnOutcome,
  pub(crate) retry: Option<Retry>,
  pub(crate) steering: VecDeque<RunId>,
  pub(crate) turn: Turn<(String, Dialog)>,
}

impl Current {
  pub(crate) fn new(
    turn: Turn<(String, Dialog)>,
    accepting: Option<Accepting>,
    history: Option<String>,
  ) -> Self {
    Self {
      accepting,
      history,
      last: TurnOutcome::ended(),
      retry: None,
      steering: VecDeque::new(),
      turn,
    }
  }
}
