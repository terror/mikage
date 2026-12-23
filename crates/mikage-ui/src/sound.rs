use super::*;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum Sound {
  Completion,
  Input,
}

impl Sound {
  fn path(self) -> &'static str {
    match (cfg!(target_os = "macos"), self) {
      (true, Self::Completion) => "/System/Library/Sounds/Glass.aiff",
      (true, Self::Input) => "/System/Library/Sounds/Ping.aiff",
      (false, Self::Completion) => {
        "/usr/share/sounds/freedesktop/stereo/complete.oga"
      }
      (false, Self::Input) => {
        "/usr/share/sounds/freedesktop/stereo/message-new-instant.oga"
      }
    }
  }

  pub(crate) fn player(self) -> Player {
    Player::audio(self.path())
  }
}
