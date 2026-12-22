use super::*;

#[derive(Serialize)]
pub(crate) struct RawTask {
  ambient: bool,
  description: &'static str,
  start_time: Option<u64>,
  task_id: &'static str,
  task_type: &'static str,
}

impl RawTask {
  pub(crate) fn new(
    task_id: &'static str,
    description: &'static str,
    start_time: Option<u64>,
  ) -> Self {
    Self {
      ambient: start_time.is_none(),
      description,
      start_time,
      task_id,
      task_type: "local_bash",
    }
  }
}
