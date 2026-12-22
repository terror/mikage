use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Task {
  pub child: ThreadId,
  pub parent: ThreadId,
  pub parent_run: Option<RunId>,
  pub run: RunId,
  pub state: TaskState,
  pub title: String,
}

impl Task {
  #[must_use]
  pub fn delivery(&self) -> Option<Delivery> {
    match self.state {
      TaskState::Ended { delivery, .. } => Some(delivery),
      TaskState::Running => None,
    }
  }

  #[must_use]
  pub fn outcome(&self) -> Option<&TaskOutcome> {
    match &self.state {
      TaskState::Ended { outcome, .. } => Some(outcome),
      TaskState::Running => None,
    }
  }

  #[must_use]
  pub fn status(&self) -> &'static str {
    self.outcome().map_or("running", TaskOutcome::name)
  }

  #[must_use]
  pub fn wake(&self) -> Option<RunId> {
    match self.delivery()? {
      Delivery::Acknowledged | Delivery::Undelivered => None,
      Delivery::Queued { run } => Some(run),
    }
  }
}
