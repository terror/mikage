use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum GitAction {
  Commit(Publish),
  CommitOnBranch,
  CreatePr,
  Pull,
  Push,
  Review,
}

impl GitAction {
  const MENU: [Self; 6] = [
    Self::Review,
    Self::CommitOnBranch,
    Self::Push,
    Self::Pull,
    Self::Commit(Publish::PullRequest),
    Self::CreatePr,
  ];

  const QUICK: [Self; 5] = [
    Self::Commit(Publish::PullRequest),
    Self::Commit(Publish::Push),
    Self::Commit(Publish::Commit),
    Self::CreatePr,
    Self::Push,
  ];

  pub(crate) fn blocked(self, s: &State, id: ThreadId) -> Option<String> {
    let thread = s.model.threads().get(&id)?;

    let refused = match self {
      Self::Commit(_) | Self::CreatePr | Self::Push | Self::Review => {
        s.model.committable(id)
      }
      Self::CommitOnBranch => s.model.switchable(id),
      Self::Pull => s.model.pullable(id),
    };

    if let Err(error) = refused {
      return Some(State::refusal(&error));
    }

    let checkout = s.model.in_checkout(id);

    let held = if !checkout {
      None
    } else if thread.branch.is_none() {
      Some("Switch to a branch before committing.")
    } else if s.model.worktree_busy(id) {
      Some("Another thread has unfinished work in this checkout.")
    } else {
      None
    };

    let clean = if thread.uncommitted {
      None
    } else if checkout {
      Some("Checkout is clean. Make changes before committing.")
    } else {
      Some("Worktree is clean. Make changes before committing.")
    };

    let unmet = match self {
      Self::Commit(_) | Self::Review => held.or(clean),
      Self::CommitOnBranch => clean,
      Self::CreatePr => held,
      Self::Pull => match (&thread.branch, thread.upstream) {
        (None, _) => Some("Detached HEAD: check out a branch before pulling."),
        (Some(_), None) => Some(
          "Current branch has no upstream configured. Push with upstream \
           first.",
        ),
        (Some(_), Some(_)) if thread.uncommitted => {
          Some("Commit or discard your changes before pulling.")
        }
        (Some(_), Some(upstream)) if upstream.diverged() => {
          Some("Branch has diverged from upstream. Rebase or merge first.")
        }
        (Some(_), Some(_)) => None,
      },
      Self::Push => match (&thread.branch, thread.upstream) {
        (None, _) => Some("Detached HEAD: check out a branch before pushing."),
        (Some(_), Some(upstream)) if upstream.behind > 0 => {
          Some("Branch is behind upstream. Pull or rebase before pushing.")
        }
        (Some(_), Some(Upstream { ahead: 0, .. })) => {
          Some("No local commits to push.")
        }
        (Some(_), Some(_) | None) => None,
      },
    };

    unmet.map(str::to_owned)
  }

  fn due(self, thread: &Thread) -> bool {
    match self {
      Self::Commit(_) | Self::CommitOnBranch | Self::Pull | Self::Review => {
        true
      }
      Self::CreatePr => {
        matches!(thread.commit, Some(CommitState::Committed { .. }))
      }
      Self::Push => {
        thread.upstream.is_some_and(|upstream| upstream.ahead > 0)
          || matches!(
            thread.commit,
            Some(CommitState::Committed { pushed: false, .. }),
          )
      }
    }
  }

  pub(crate) fn key(self) -> &'static str {
    match self {
      Self::Commit(Publish::Commit) => "commit-changes-commit",
      Self::Commit(Publish::PullRequest) => "commit-changes-pr",
      Self::Commit(Publish::Push) => "commit-changes-push",
      Self::CommitOnBranch => "git-commit-branch",
      Self::CreatePr => "git-pr",
      Self::Pull => "git-pull",
      Self::Push => "git-push",
      Self::Review => "git-commit",
    }
  }

  pub(crate) fn label(self) -> &'static str {
    match self {
      Self::Commit(Publish::Commit) => "Commit",
      Self::Commit(Publish::PullRequest) => "Commit, push & PR",
      Self::Commit(Publish::Push) => "Commit & push",
      Self::CommitOnBranch => "Commit on new branch\u{2026}",
      Self::CreatePr => "Create PR",
      Self::Pull => "Pull",
      Self::Push => "Push",
      Self::Review => "Commit\u{2026}",
    }
  }

  pub(crate) fn menu(s: &State, id: ThreadId) -> impl Iterator<Item = Self> {
    let uncommitted = s
      .model
      .threads()
      .get(&id)
      .is_some_and(|thread| thread.uncommitted);

    Self::MENU
      .into_iter()
      .filter(move |action| match action {
        Self::Commit(_) => uncommitted,
        Self::CreatePr => !uncommitted,
        Self::CommitOnBranch | Self::Pull | Self::Push | Self::Review => true,
      })
      .filter(move |action| action.offered(s, id))
  }

  pub(crate) fn offered(self, s: &State, id: ThreadId) -> bool {
    let Some(thread) = s.model.threads().get(&id) else {
      return false;
    };

    let push = thread.remote.is_some();

    match self {
      Self::Commit(Publish::Commit) | Self::CommitOnBranch | Self::Review => {
        true
      }
      Self::Commit(Publish::PullRequest) | Self::CreatePr => {
        push && thread.pull_request.is_none() && !s.on_default(id)
      }
      Self::Commit(Publish::Push) | Self::Pull | Self::Push => push,
    }
  }

  pub(crate) fn perform(self, s: &mut State, tx: &mut Tx) {
    match self {
      Self::Commit(publish) => s.commit(publish),
      Self::CommitOnBranch => s.open_branches(BranchIntent::Commit, tx),
      Self::CreatePr => s.create_pull_request(),
      Self::Pull => s.pull(),
      Self::Push => s.push(),
      Self::Review => s.open_commit(tx),
    }
  }

  pub(crate) fn quick(s: &State, id: ThreadId) -> Option<Self> {
    let thread = s.model.threads().get(&id)?;

    Self::QUICK.into_iter().find(|action| {
      action.offered(s, id)
        && action.due(thread)
        && action.blocked(s, id).is_none()
    })
  }

  pub(crate) fn reviewed(
    s: &State,
    id: ThreadId,
  ) -> impl Iterator<Item = Self> {
    Self::QUICK.into_iter().filter(move |action| {
      matches!(action, Self::Commit(_)) && action.offered(s, id)
    })
  }
}
