use super::*;

#[derive(Serialize)]
#[serde(rename_all = "snake_case", tag = "subtype")]
pub(crate) enum RawNotice {
  BackgroundTasksChanged { tasks: Vec<RawTask> },
  CompactBoundary { compact_metadata: Value },
  TaskNotification { summary: &'static str },
}
