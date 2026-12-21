use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Task {
  pub acknowledged: bool,
  pub child: ThreadId,
  pub outcome: Option<TaskOutcome>,
  pub parent: ThreadId,
  pub parent_run: Option<RunId>,
  pub run: RunId,
  pub title: String,
  pub wake: Option<RunId>,
}

impl Task {
  #[must_use]
  pub fn status(&self) -> &'static str {
    self.outcome.as_ref().map_or("running", TaskOutcome::name)
  }
}
