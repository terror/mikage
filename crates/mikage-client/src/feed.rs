use super::*;

pub enum Feed {
  Connected(Client),
  Disconnected,
  Mismatch(Skew),
  Notification(Notification),
}
