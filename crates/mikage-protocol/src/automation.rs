use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Automation {
  pub next: Option<Timestamp>,
  pub paused: bool,
  pub runs: Vec<RunId>,
  pub skipped: Option<String>,
  pub spec: AutomationSpec,
  pub thread: Option<ThreadId>,
}
