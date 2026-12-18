use super::*;

pub(crate) enum Message {
  Connected(Connection),
  Disconnected,
  Error(String),
  Notification(Notification),
  Select(Selection),
}
