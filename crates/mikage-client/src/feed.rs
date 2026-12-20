use super::*;

pub enum Feed {
  Connected(Client),
  Disconnected,
  Notification(Notification),
}
