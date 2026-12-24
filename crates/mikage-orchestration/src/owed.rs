use super::*;

#[derive(Clone, Debug)]
pub(crate) enum Owed {
  Cleanup {
    cleanup: CleanupId,
    path: Utf8PathBuf,
    thread: ThreadId,
  },
  Clone {
    clone: CloneId,
  },
  Commit {
    thread: ThreadId,
  },
  Turn {
    runs: Vec<RunId>,
    thread: ThreadId,
  },
  Worktree {
    thread: ThreadId,
  },
}

impl Owed {
  pub(crate) fn all(state: &State) -> Vec<Self> {
    let cleanups = state.cleanup().into_iter().flat_map(|cleanup| {
      cleanup.pending.iter().map(|thread| Self::Cleanup {
        cleanup: cleanup.id,
        path: state
          .threads()
          .get(thread)
          .map_or_default(|thread| thread.worktree.clone()),
        thread: *thread,
      })
    });

    let threads = state.threads().iter().flat_map(|(id, thread)| {
      let commit = thread
        .commit
        .as_ref()
        .is_some_and(CommitState::pending)
        .then_some(Self::Commit { thread: *id });

      let runs = state
        .queue(*id)
        .into_iter()
        .map(|(run, _)| run)
        .collect::<Vec<RunId>>();

      let turn = (thread.is_open() && !thread.paused() && !runs.is_empty())
        .then_some(Self::Turn { runs, thread: *id });

      let worktree = thread
        .worktree_state
        .pending()
        .then_some(Self::Worktree { thread: *id });

      [commit, turn, worktree].into_iter().flatten()
    });

    let clones = state
      .clones()
      .iter()
      .filter(|(_, clone)| clone.cloning())
      .map(|(id, _)| Self::Clone { clone: *id });

    cleanups.chain(clones).chain(threads).collect()
  }

  pub(crate) fn failed(self, message: &str) -> Vec<Event> {
    match self {
      Self::Cleanup {
        cleanup,
        path,
        thread,
      } => vec![Event::WorktreeCleaned {
        cleanup,
        entry: CleanupEntry {
          outcome: CleanupOutcome::Failed {
            message: message.into(),
          },
          path,
          thread,
        },
      }],
      Self::Clone { clone } => vec![Event::CloneFailed {
        id: clone,
        message: message.into(),
      }],
      Self::Commit { thread } => vec![Event::WorktreeCommitFailed {
        commit: None,
        message: message.into(),
        thread,
      }],
      Self::Turn { runs, .. } => runs
        .into_iter()
        .map(|id| Event::RunFailed {
          id,
          message: message.into(),
          transcript: Transcript::default(),
        })
        .collect(),
      Self::Worktree { thread } => vec![Event::WorktreeFailed {
        message: message.into(),
        thread,
      }],
    }
  }

  pub(crate) fn settled_by(&self, effect: &Effect) -> bool {
    match self {
      Self::Cleanup {
        cleanup, thread, ..
      } => matches!(
        effect,
        Effect::CleanWorktree { cleanup: id, .. }
          if id == cleanup && effect.thread() == Some(*thread)
      ),
      Self::Clone { clone } => {
        matches!(effect, Effect::Clone { clone: id } if id == clone)
      }
      Self::Commit { thread } => {
        matches!(effect, Effect::Commit { .. } | Effect::Sync { .. })
          && effect.thread() == Some(*thread)
      }
      Self::Turn { thread, .. } => {
        matches!(effect, Effect::StartTurn { .. })
          && effect.thread() == Some(*thread)
      }
      Self::Worktree { thread } => {
        matches!(
          effect,
          Effect::AddWorktree { .. }
            | Effect::Rewind { .. }
            | Effect::StartTurn { .. }
        ) && effect.thread() == Some(*thread)
      }
    }
  }
}
