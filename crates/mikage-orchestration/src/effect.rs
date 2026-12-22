use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, VariantNames)]
#[serde(rename_all = "kebab-case", tag = "type")]
#[strum(serialize_all = "kebab-case")]
pub(crate) enum Effect {
  AddWorktree {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    base: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    checkpoint: Option<String>,
    thread: ThreadId,
  },
  CleanWorktree {
    cleanup: CleanupId,
    path: Utf8PathBuf,
    thread: ThreadId,
  },
  CloseThread {
    thread: ThreadId,
  },
  Commit {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    message: Option<String>,
    #[serde(flatten)]
    publish: Publish,
    thread: ThreadId,
  },
  DeleteWorktree {
    root: Utf8PathBuf,
    thread: ThreadId,
    worktree: Utf8PathBuf,
  },
  RemoveWorktree {
    thread: ThreadId,
  },
  Rewind {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    checkpoint: Option<String>,
    thread: ThreadId,
  },
  StartTurn {
    harness: HarnessName,
    run: RunId,
    thread: ThreadId,
  },
  Summarize {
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
  pub(crate) fn enqueue(&self, command: CommandId) -> Enqueue {
    Enqueue {
      command,
      effect: serde_json::to_string(self).unwrap(),
      thread: self.lane(),
    }
  }

  pub(crate) fn failed(&self, message: &str) -> Vec<Event> {
    match self {
      Self::AddWorktree { thread, .. } => vec![Event::WorktreeFailed {
        message: message.into(),
        thread: *thread,
      }],
      Self::CleanWorktree {
        cleanup,
        path,
        thread,
      } => vec![Event::WorktreeCleaned {
        cleanup: *cleanup,
        entry: CleanupEntry {
          outcome: CleanupOutcome::Failed {
            message: message.into(),
          },
          path: path.clone(),
          thread: *thread,
        },
      }],
      Self::Commit { thread, .. } => vec![Event::WorktreeCommitFailed {
        commit: None,
        message: message.into(),
        thread: *thread,
      }],
      Self::CloseThread { .. }
      | Self::DeleteWorktree { .. }
      | Self::RemoveWorktree { .. }
      | Self::Rewind { .. }
      | Self::Summarize { .. }
      | Self::Title { .. } => Vec::new(),
      Self::StartTurn { run, .. } => vec![Event::RunFailed {
        id: *run,
        message: message.into(),
        transcript: Transcript::default(),
      }],
    }
  }

  pub(crate) fn lane(&self) -> Option<ThreadId> {
    match self {
      Self::AddWorktree { .. }
      | Self::CleanWorktree { .. }
      | Self::CloseThread { .. }
      | Self::Commit { .. }
      | Self::DeleteWorktree { .. }
      | Self::RemoveWorktree { .. }
      | Self::Rewind { .. }
      | Self::StartTurn { .. } => Some(self.thread()),
      Self::Summarize { .. } | Self::Title { .. } => None,
    }
  }

  pub(crate) fn retryable(&self) -> bool {
    match self {
      Self::AddWorktree { .. }
      | Self::CleanWorktree { .. }
      | Self::DeleteWorktree { .. }
      | Self::RemoveWorktree { .. }
      | Self::Rewind { .. } => true,
      Self::CloseThread { .. }
      | Self::Commit { .. }
      | Self::StartTurn { .. }
      | Self::Summarize { .. }
      | Self::Title { .. } => false,
    }
  }

  pub(crate) fn thread(&self) -> ThreadId {
    match self {
      Self::AddWorktree { thread, .. }
      | Self::CleanWorktree { thread, .. }
      | Self::CloseThread { thread }
      | Self::Commit { thread, .. }
      | Self::DeleteWorktree { thread, .. }
      | Self::RemoveWorktree { thread }
      | Self::Rewind { thread, .. }
      | Self::StartTurn { thread, .. }
      | Self::Summarize { thread, .. }
      | Self::Title { thread, .. } => *thread,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn lane() {
    let thread = ThreadId::generate();

    assert_eq!(Effect::RemoveWorktree { thread }.lane(), Some(thread));

    assert_eq!(
      Effect::Summarize {
        run: RunId::generate(),
        thread,
      }
      .lane(),
      None,
    );
  }

  #[test]
  fn retryable() {
    #[track_caller]
    fn case(effect: &Effect, expected: bool) {
      assert_eq!(effect.retryable(), expected);
    }

    let thread = ThreadId::generate();

    case(
      &Effect::AddWorktree {
        base: None,
        checkpoint: None,
        thread,
      },
      true,
    );

    case(
      &Effect::Commit {
        message: Some("foo".into()),
        publish: Publish::Commit,
        thread,
      },
      false,
    );
  }
}
