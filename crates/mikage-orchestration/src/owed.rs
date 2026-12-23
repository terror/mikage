use super::*;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Owed {
  Cleanup {
    cleanup: CleanupId,
    thread: ThreadId,
  },
  Commit {
    thread: ThreadId,
  },
  Turn {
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
        thread: *thread,
      })
    });

    let threads = state.threads().iter().flat_map(|(id, thread)| {
      let commit =
        matches!(thread.commit, Some(CommitState::Committing { .. }))
          .then_some(Self::Commit { thread: *id });

      let turn =
        (thread.is_open() && !thread.paused() && !state.queue(*id).is_empty())
          .then_some(Self::Turn { thread: *id });

      let worktree = thread
        .worktree_state
        .pending()
        .then_some(Self::Worktree { thread: *id });

      [commit, turn, worktree].into_iter().flatten()
    });

    cleanups.chain(threads).collect()
  }

  pub(crate) fn failed(self, state: &State, message: &str) -> Vec<Event> {
    match self {
      Self::Cleanup { cleanup, thread } => vec![Event::WorktreeCleaned {
        cleanup,
        entry: CleanupEntry {
          outcome: CleanupOutcome::Failed {
            message: message.into(),
          },
          path: state
            .threads()
            .get(&thread)
            .map_or_default(|thread| thread.worktree.clone()),
          thread,
        },
      }],
      Self::Commit { thread } => vec![Event::WorktreeCommitFailed {
        commit: None,
        message: message.into(),
        thread,
      }],
      Self::Turn { thread } => state
        .queue(thread)
        .into_iter()
        .map(|(id, _)| Event::RunFailed {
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

  pub(crate) fn settled_by(self, effect: &Effect) -> bool {
    match self {
      Self::Cleanup { cleanup, thread } => matches!(
        effect,
        Effect::CleanWorktree { cleanup: id, .. }
          if *id == cleanup && effect.thread() == thread
      ),
      Self::Commit { thread } => {
        matches!(effect, Effect::Commit { .. } | Effect::Sync { .. })
          && effect.thread() == thread
      }
      Self::Turn { thread } => {
        matches!(effect, Effect::StartTurn { .. }) && effect.thread() == thread
      }
      Self::Worktree { thread } => {
        matches!(
          effect,
          Effect::AddWorktree { .. }
            | Effect::Rewind { .. }
            | Effect::StartTurn { .. }
        ) && effect.thread() == thread
      }
    }
  }
}
