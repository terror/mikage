#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SendState {
  Empty,
  Follow,
  Send,
  Stop,
  Stopping,
  Update,
}

impl SendState {
  pub(crate) fn new(draft: bool, running: bool, stopping: bool) -> Self {
    match (draft, running, stopping) {
      (_, true, true) => Self::Stopping,
      (true, true, false) => Self::Follow,
      (false, true, false) => Self::Stop,
      (true, false, _) => Self::Send,
      (false, false, _) => Self::Empty,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    #[track_caller]
    fn case(draft: bool, running: bool, stopping: bool, expected: SendState) {
      assert_eq!(SendState::new(draft, running, stopping), expected);
    }

    case(false, false, false, SendState::Empty);
    case(true, false, false, SendState::Send);
    case(false, true, false, SendState::Stop);
    case(true, true, false, SendState::Follow);
    case(false, true, true, SendState::Stopping);
  }
}
