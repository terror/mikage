use super::*;

pub(crate) enum Message {
  CancelFailed(RunId),
  Connected(Connection),
  Diff(ThreadId, Vec<FileDiff>),
  Disconnected,
  Error(String),
  Harnesses(Vec<HarnessName>),
  Notification(Notification),
  Select(Selection),
}
