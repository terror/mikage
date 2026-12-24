use super::*;

#[derive(Debug, PartialEq)]
pub(crate) enum Submission {
  Command(Command),
  Nothing,
  Snooze {
    threads: Vec<ThreadId>,
    until: Timestamp,
  },
  Visit(Command),
}

impl From<Vec<mikage_protocol::Change>> for Submission {
  fn from(changes: Vec<mikage_protocol::Change>) -> Self {
    if changes.is_empty() {
      Self::Nothing
    } else {
      Self::Command(Command::ConfigureSettings { changes })
    }
  }
}
