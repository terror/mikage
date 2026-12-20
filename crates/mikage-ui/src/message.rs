use super::*;

pub(crate) enum Message {
  Branches(ProjectId, Vec<String>, Option<String>),
  CancelFailed(RunId),
  Connected(Arc<dyn Remote>),
  Diff(ThreadId, Vec<FileDiff>),
  Disconnected,
  Error(String),
  Files((ProjectId, Option<ThreadId>), Vec<String>),
  Harnesses(Vec<HarnessName>),
  Notification(Notification),
  Select(Selection),
}
