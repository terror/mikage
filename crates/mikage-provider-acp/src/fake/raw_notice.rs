use super::*;

#[derive(Serialize)]
#[serde(rename_all = "snake_case", tag = "subtype")]
pub(crate) enum RawNotice {
  BackgroundTasksChanged { tasks: Vec<RawTask> },
  TaskNotification { summary: &'static str },
}
