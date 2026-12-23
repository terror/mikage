use super::*;

#[derive(Debug)]
pub enum Incoming {
  Answer(Result<Answer>),
  Compacted(Reduction),
  Finished(String),
  Jobs(Vec<Job>),
  Permission(Permission),
  Quota(v1::QuotaStatusUpdateNotification),
  Retrying(Retry),
  Update(v1::SessionNotification),
}

impl Incoming {
  pub(crate) fn outlives_history(&self) -> bool {
    match self {
      Self::Compacted(_)
      | Self::Finished(_)
      | Self::Jobs(_)
      | Self::Retrying(_) => false,
      Self::Answer(_) | Self::Permission(_) | Self::Quota(_) => true,
      Self::Update(notification) => matches!(
        notification.update,
        v1::SessionUpdate::AvailableCommandsUpdate(_),
      ),
    }
  }
}
