use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Automation {
  pub runs: Vec<RunId>,
  pub skipped: Option<String>,
  pub spec: AutomationSpec,
  pub state: AutomationState,
  pub thread: Option<ThreadId>,
}

impl Automation {
  #[must_use]
  pub fn next(&self) -> Option<Timestamp> {
    match self.state {
      AutomationState::Active { next } => next,
      AutomationState::Paused => None,
    }
  }

  #[must_use]
  pub fn paused(&self) -> bool {
    self.state == AutomationState::Paused
  }

  pub(crate) fn reschedule(&mut self, time: Option<Timestamp>) {
    if let AutomationState::Active { next } = &mut self.state {
      *next = time;
    }
  }
}
