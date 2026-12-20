use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, VariantNames)]
#[serde(rename_all = "kebab-case", tag = "type")]
#[strum(serialize_all = "kebab-case")]
pub(crate) enum Effect {
  AddWorktree {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    base: Option<String>,
    thread: ThreadId,
  },
  Commit {
    message: String,
    push: bool,
    thread: ThreadId,
  },
  RemoveWorktree {
    thread: ThreadId,
  },
  StartTurn {
    harness: HarnessName,
    run: RunId,
    thread: ThreadId,
  },
  Title {
    harness: HarnessName,
    run: RunId,
    thread: ThreadId,
  },
}

impl Effect {
  pub(crate) fn failed(&self, message: &str) -> Vec<Event> {
    match self {
      Self::AddWorktree { thread, .. } => vec![Event::WorktreeFailed {
        message: message.into(),
        thread: *thread,
      }],
      Self::Commit { thread, .. } => vec![Event::WorktreeCommitFailed {
        commit: None,
        message: message.into(),
        thread: *thread,
      }],
      Self::RemoveWorktree { .. } | Self::Title { .. } => Vec::new(),
      Self::StartTurn { run, .. } => vec![Event::RunFailed {
        id: *run,
        message: message.into(),
        transcript: Transcript::default(),
      }],
    }
  }

  pub(crate) fn lane(&self) -> Option<ThreadId> {
    match self {
      Self::Title { .. } => None,
      _ => Some(self.thread()),
    }
  }

  pub(crate) fn retryable(&self) -> bool {
    match self {
      Self::AddWorktree { .. } | Self::RemoveWorktree { .. } => true,
      Self::Commit { .. } | Self::StartTurn { .. } | Self::Title { .. } => {
        false
      }
    }
  }

  pub(crate) fn thread(&self) -> ThreadId {
    match self {
      Self::AddWorktree { thread, .. }
      | Self::Commit { thread, .. }
      | Self::RemoveWorktree { thread }
      | Self::StartTurn { thread, .. }
      | Self::Title { thread, .. } => *thread,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn retryable() {
    #[track_caller]
    fn case(effect: &Effect, expected: bool) {
      assert_eq!(effect.retryable(), expected);
    }

    let thread = ThreadId::generate();

    case(&Effect::AddWorktree { base: None, thread }, true);

    case(
      &Effect::Commit {
        message: "foo".into(),
        push: false,
        thread,
      },
      false,
    );
  }
}
