use super::*;

#[derive(Debug)]
pub enum Incoming {
  Permission(Permission),
  Update(v1::SessionNotification),
}
