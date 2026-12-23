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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fetch: Option<String>,
    thread: ThreadId,
  },
  CleanWorktree {
    cleanup: CleanupId,
    path: Utf8PathBuf,
    thread: ThreadId,
  },
  Clone {
    clone: CloneId,
  },
  CloseThread {
    thread: ThreadId,
  },
  Commit {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    files: Option<Vec<String>>,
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
  Suggest {
    run: RunId,
    thread: ThreadId,
  },
  Summarize {
    run: RunId,
    thread: ThreadId,
  },
  Sync {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    branch: Option<String>,
    sync: SyncKind,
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
      Self::Clone { clone } => vec![Event::CloneFailed {
        id: *clone,
        message: message.into(),
      }],
      Self::Commit { thread, .. } | Self::Sync { thread, .. } => {
        vec![Event::WorktreeCommitFailed {
          commit: None,
          message: message.into(),
          thread: *thread,
        }]
      }
      Self::CloseThread { .. }
      | Self::DeleteWorktree { .. }
      | Self::RemoveWorktree { .. }
      | Self::Rewind { .. }
      | Self::Suggest { .. }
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
      | Self::StartTurn { .. }
      | Self::Sync { .. } => self.thread(),
      Self::Clone { .. }
      | Self::Suggest { .. }
      | Self::Summarize { .. }
      | Self::Title { .. } => None,
    }
  }

  pub(crate) fn retryable(&self) -> bool {
    match self {
      Self::AddWorktree { .. }
      | Self::CleanWorktree { .. }
      | Self::DeleteWorktree { .. }
      | Self::RemoveWorktree { .. }
      | Self::Rewind { .. } => true,
      Self::Clone { .. }
      | Self::CloseThread { .. }
      | Self::Commit { .. }
      | Self::StartTurn { .. }
      | Self::Suggest { .. }
      | Self::Summarize { .. }
      | Self::Sync { .. }
      | Self::Title { .. } => false,
    }
  }

  pub(crate) fn thread(&self) -> Option<ThreadId> {
    match self {
      Self::Clone { .. } => None,
      Self::AddWorktree { thread, .. }
      | Self::CleanWorktree { thread, .. }
      | Self::CloseThread { thread }
      | Self::Commit { thread, .. }
      | Self::DeleteWorktree { thread, .. }
      | Self::RemoveWorktree { thread }
      | Self::Rewind { thread, .. }
      | Self::StartTurn { thread, .. }
      | Self::Suggest { thread, .. }
      | Self::Summarize { thread, .. }
      | Self::Sync { thread, .. }
      | Self::Title { thread, .. } => Some(*thread),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn matching(predicate: fn(&Effect) -> bool) -> BTreeSet<String> {
    let (_, effects) = formats::samples();

    effects
      .iter()
      .filter(|effect| predicate(effect))
      .map(|effect| {
        serde_json::to_value(effect).unwrap()["type"]
          .as_str()
          .unwrap()
          .to_owned()
      })
      .collect()
  }

  #[test]
  fn lane() {
    assert_eq!(
      matching(|effect| effect.lane().is_none()),
      ["clone", "suggest", "summarize", "title"]
        .map(str::to_owned)
        .into(),
    );

    assert_eq!(
      matching(|effect| effect.lane() == Some(formats::id(1))),
      [
        "add-worktree",
        "clean-worktree",
        "close-thread",
        "commit",
        "delete-worktree",
        "remove-worktree",
        "rewind",
        "start-turn",
        "sync",
      ]
      .map(str::to_owned)
      .into(),
    );
  }

  #[test]
  fn retryable() {
    assert_eq!(
      matching(Effect::retryable),
      [
        "add-worktree",
        "clean-worktree",
        "delete-worktree",
        "remove-worktree",
        "rewind",
      ]
      .map(str::to_owned)
      .into(),
    );
  }
}
