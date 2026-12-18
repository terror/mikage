use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Task {
  pub acknowledged: bool,
  pub child: ThreadId,
  pub parent: ThreadId,
  #[serde(default)]
  pub parent_run: Option<RunId>,
  pub run: RunId,
  pub state: TaskState,
  pub title: String,
  pub wake: Option<RunId>,
}
