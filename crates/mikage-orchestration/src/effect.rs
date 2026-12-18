use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub(crate) enum Effect {
  AddWorktree { thread: ThreadId },
  RemoveWorktree { thread: ThreadId },
}

impl Effect {
  pub(crate) fn failed(&self, message: &str) -> Vec<Event> {
    match self {
      Self::AddWorktree { thread } => vec![Event::WorktreeFailed {
        message: message.into(),
        thread: *thread,
      }],
      Self::RemoveWorktree { .. } => Vec::new(),
    }
  }

  pub(crate) fn thread(&self) -> ThreadId {
    match self {
      Self::AddWorktree { thread } | Self::RemoveWorktree { thread } => *thread,
    }
  }
}
