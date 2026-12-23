use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Card {
  Actions(ThreadId),
  #[default]
  Hidden,
  Shown(ThreadId),
}

impl Card {
  pub(crate) fn act(self, id: ThreadId, inside: bool) -> Self {
    if inside {
      Self::Actions(id)
    } else if self == Self::Actions(id) {
      Self::Hidden
    } else {
      self
    }
  }

  pub(crate) fn rest(self, id: ThreadId, inside: bool) -> Self {
    match (self, inside) {
      (Self::Actions(over), true) if over == id => self,
      (_, true) => Self::Shown(id),
      (Self::Actions(over) | Self::Shown(over), false) if over == id => {
        Self::Hidden
      }
      (_, false) => self,
    }
  }

  pub(crate) fn thread(self) -> Option<ThreadId> {
    match self {
      Self::Actions(_) | Self::Hidden => None,
      Self::Shown(id) => Some(id),
    }
  }
}
