use super::*;

#[derive(Debug)]
pub enum Incoming {
  Permission(Permission),
  Quota(v1::QuotaStatusUpdateNotification),
  Update(v1::SessionNotification),
}
