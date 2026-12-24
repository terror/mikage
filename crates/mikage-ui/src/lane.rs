use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Lane {
  NeedsYou,
  Recent,
  Working,
}

impl Lane {
  pub(crate) const ALL: [Self; 3] =
    all![Self::NeedsYou, Self::Working, Self::Recent];

  pub(crate) fn of(status: Status) -> Option<Self> {
    match status {
      Status::Failed | Status::Limited | Status::Stopped | Status::Unread => {
        Some(Self::Recent)
      }
      Status::Idle => None,
      Status::NeedsYou => Some(Self::NeedsYou),
      Status::Unknown | Status::Working => Some(Self::Working),
    }
  }

  pub(crate) fn rank(self) -> usize {
    Self::ALL
      .iter()
      .position(|lane| *lane == self)
      .unwrap_or_default()
  }

  pub(crate) fn title(self) -> &'static str {
    match self {
      Self::NeedsYou => "Needs you",
      Self::Recent => "Recent",
      Self::Working => "Working",
    }
  }
}
