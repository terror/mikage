use super::*;

pub(crate) enum Message {
  CancelFailed(RunId),
  Connected(Connection),
  Disconnected,
  Error(String),
  Notification(Notification),
  Select(Selection),
}
