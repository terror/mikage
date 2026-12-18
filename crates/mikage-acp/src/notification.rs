use super::*;

pub trait Notification: Serialize {
  const NAME: &'static str;
}

impl Notification for v1::CancelNotification {
  const NAME: &'static str = AGENT_METHOD_NAMES.session_cancel;
}
