use super::*;

pub(crate) fn branches(s: &mut State) {
  demo(s);

  let thread = s.thread().unwrap();

  let run = s.running(thread).unwrap();

  apply(
    s,
    &Event::RunCompleted {
      id: run,
      stop_reason: StopReason::EndTurn,
      transcript: s.model.runs()[&run].transcript.clone(),
    },
  );

  let current = s.model.threads()[&thread].branch.clone();

  s.open_popover(Popover::Branches(BranchPicker {
    listing: Listing::Ready(Branches {
      current: current.clone(),
      default: Some("main".into()),
      names: current
        .into_iter()
        .chain(demo::script::BRANCHES.map(Into::into))
        .collect(),
      occupied: vec!["main".into()],
    }),
    ..BranchPicker::new(BranchIntent::Switch, thread)
  }));
}

fn checked_out(s: &mut State) -> Demo {
  let mut demo = populate(s);

  list_branches(s, demo.project);

  let session =
    checkout_thread(s, demo.spare(), demo.project, "Tighten the README intro");

  let thread = s.model.sessions()[&session].thread;

  Turn::new(
    session,
    "Cut the README intro to two sentences.",
    4 * MINUTE,
  )
  .completed(
    3 * MINUTE,
    vec![message(
      "The intro is two sentences now: what mikage is, and how to start it.",
    )],
  )
  .play(s, unix_ms());

  apply(
    s,
    &Event::WorktreeChanged {
      files: vec![
        FileChange {
          additions: 2,
          deletions: 9,
          path: "README.md".into(),
        },
        FileChange {
          additions: 14,
          deletions: 3,
          path: "notes/ideas.md".into(),
        },
      ],
      thread,
      uncommitted: true,
    },
  );

  s.select(Selection::Thread(thread));

  demo
}

pub(crate) fn checkout(s: &mut State) {
  checked_out(s);
}

pub(crate) fn checkout_commit(s: &mut State) {
  checkout(s);
  s.commit(Publish::Commit);
}

pub(crate) fn checkout_rewind(s: &mut State) {
  checkout(s);

  let thread = s.thread().unwrap();

  s.overlays.dialog = s
    .model
    .runs_of(thread)
    .next()
    .map(|(id, _)| Dialog::Rewind(id));
}

pub(crate) fn checkout_shared(s: &mut State) {
  let mut demo = checked_out(s);

  let project = s.project().unwrap();

  let session =
    checkout_thread(s, demo.spare(), project, "Update the changelog");

  Turn::new(session, "Add this week's changes.", MINUTE).play(s, unix_ms());
}

fn checkout_thread(
  s: &mut State,
  thread: ThreadId,
  project: ProjectId,
  title: &str,
) -> SessionId {
  let session = SessionId::generate();

  let worktree = s.model.projects()[&project].root.clone();

  for event in [
    Event::ThreadCreated {
      id: thread,
      parent: None,
      pending: true,
      project,
      title: title.into(),
      worktree,
    },
    Event::WorktreeAdded {
      base: Some("main".into()),
      branch: Some("main".into()),
      remote: Some("origin".into()),
      thread,
    },
    Event::SessionStarted {
      capabilities: Capabilities::default(),
      harness: HarnessName::default_harness(),
      id: session,
      native: None,
      since: None,
      thread,
    },
  ] {
    apply(s, &event);
  }

  session
}

pub(crate) fn commit(s: &mut State) {
  demo(s);
  commit_dialog(s);
}

pub(crate) fn commit_default(s: &mut State) {
  checkout(s);
  commit_dialog(s);
}

fn commit_dialog(s: &mut State) {
  let thread = s.thread().unwrap();

  let Thread {
    branch, changes, ..
  } = s.model.threads()[&thread].clone();

  s.overlays.dialog = Some(Dialog::Commit(CommitDialog {
    excluded: changes
      .last()
      .map(|file| file.path.clone())
      .into_iter()
      .collect(),
    files: Listing::Ready(changes),
    ..CommitDialog::new(branch, thread)
  }));
}

pub(crate) fn commit_generating(s: &mut State) {
  demo(s);

  let thread = s.thread().unwrap();

  for event in [
    Event::WorktreeCommitting {
      message: None,
      publish: Publish::PullRequest,
      thread,
    },
    Event::WorktreeCommitPhase {
      phase: CommitPhase::Generating,
      thread,
    },
  ] {
    apply(s, &event);
  }
}

pub(crate) fn git_options(s: &mut State) {
  pull_request(s);

  let thread = s.thread().unwrap();

  apply(
    s,
    &Event::UpstreamChanged {
      thread,
      upstream: Some(Upstream {
        ahead: 2,
        behind: 1,
      }),
    },
  );

  s.open_popover(Popover::Git);
}

pub(crate) fn pull_request(s: &mut State) {
  pull_request_with(
    s,
    PullRequestStatus {
      checks: Checks {
        failing: 0,
        passing: 3,
        pending: 0,
      },
      review: Some(ReviewDecision::Approved),
      state: PullRequestState::Open,
    },
  );
}

pub(crate) fn pull_request_draft(s: &mut State) {
  pull_request_with(
    s,
    PullRequestStatus {
      checks: Checks {
        failing: 2,
        passing: 5,
        pending: 1,
      },
      review: Some(ReviewDecision::ChangesRequested),
      state: PullRequestState::Draft,
    },
  );
}

pub(crate) fn pull_request_merged(s: &mut State) {
  pull_request_with(
    s,
    PullRequestStatus {
      checks: Checks {
        failing: 0,
        passing: 3,
        pending: 0,
      },
      review: Some(ReviewDecision::Approved),
      state: PullRequestState::Merged,
    },
  );
}

fn pull_request_with(s: &mut State, status: PullRequestStatus) {
  demo(s);

  let thread = s.thread().unwrap();

  for event in [
    Event::WorktreeCommitting {
      message: None,
      publish: Publish::PullRequest,
      thread,
    },
    Event::PullRequestOpened {
      pull_request: PullRequest {
        number: 128,
        status: Some(status),
        title: "Add a sidebar shortcut".into(),
        url: "https://github.com/example/mikage/pull/128".into(),
      },
      thread,
    },
    Event::WorktreeCommitted {
      commit: demo::script::COMMIT.into(),
      pushed: true,
      thread,
    },
  ] {
    apply(s, &event);
  }
}

pub(crate) fn push_failed(s: &mut State) {
  pull_request(s);

  let thread = s.thread().unwrap();

  for event in [
    Event::WorktreeCommitting {
      message: None,
      publish: Publish::Push,
      thread,
    },
    Event::WorktreeCommitFailed {
      commit: Some(demo::script::COMMIT.into()),
      message: "fatal: unable to access 'https://github.com/example/mikage/': Could not resolve host: github.com".into(),
      thread,
    },
    Event::UpstreamChanged {
      thread,
      upstream: Some(Upstream {
        ahead: 1,
        behind: 0,
      }),
    },
  ] {
    apply(s, &event);
  }
}
