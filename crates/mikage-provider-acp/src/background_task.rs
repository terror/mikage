use super::*;

#[derive(Debug, Deserialize)]
pub(crate) struct BackgroundTask {
  #[serde(default)]
  pub(crate) ambient: bool,
  description: String,
  start_time: Option<Timestamp>,
  task_id: String,
  task_type: String,
}

impl Normalize<Job> for BackgroundTask {
  fn normalize(self) -> Job {
    Job {
      id: self.task_id,
      kind: match self.task_type.as_str() {
        "local_agent" => JobKind::Subagent,
        "local_bash" => JobKind::Command,
        _ => JobKind::Other,
      },
      started: self.start_time,
      title: self.description,
    }
  }
}
