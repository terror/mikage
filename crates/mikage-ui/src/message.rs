use super::*;

pub(crate) enum Message {
  CancelFailed(RunId),
  Connected(Connection),
  Disconnected,
  Error(String),
  Harnesses(Vec<HarnessName>),
  Notification(Notification),
  Select(Selection),
}
