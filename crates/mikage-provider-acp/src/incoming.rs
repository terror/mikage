use super::*;

#[derive(Debug)]
pub enum Incoming {
  Finished(String),
  Jobs(Vec<Job>),
  Permission(Permission),
  Quota(v1::QuotaStatusUpdateNotification),
  Update(v1::SessionNotification),
}

impl Incoming {
  pub(crate) fn outlives_history(&self) -> bool {
    match self {
      Self::Finished(_) | Self::Jobs(_) => false,
      Self::Permission(_) | Self::Quota(_) => true,
      Self::Update(notification) => matches!(
        notification.update,
        v1::SessionUpdate::AvailableCommandsUpdate(_),
      ),
    }
  }
}
