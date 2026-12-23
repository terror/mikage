use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Consent {
  Asked(NotificationMode),
  Refused(rune_notify::Permission),
  Unasked,
}
