use super::*;

pub(crate) fn delete_confirm(s: &mut State) {
  demo(s);
  s.overlays.dialog = s
    .thread()
    .map(|thread| Dialog::Confirm(Confirm::DeleteThreads(vec![thread])));
}

pub(crate) fn inbox(s: &mut State) {
  demo(s);
  s.select(Selection::Inbox);
}

pub(crate) fn multi_select(s: &mut State) {
  sidebar(s);

  let rows = s.row_threads();

  s.batch.extend(rows[3], &rows, Some(rows[1]));
}

pub(crate) fn settled(s: &mut State) {
  sidebar(s);

  for title in ["Tidy error types", "Migrate blog to markdown"] {
    let id = titled(s, title);

    let sessions = s
      .model
      .live_sessions(id)
      .map(|(session, _)| session)
      .collect::<Vec<SessionId>>();

    for session in sessions {
      apply(s, &Event::SessionEnded { id: session });
    }

    apply(s, &Event::ThreadClosed { id });
  }

  s.settled = Visibility::Shown;
}

pub(crate) fn sheet(s: &mut State) {
  demo(s);
  s.frame = Frame::Narrow {
    sheet: Visibility::Shown,
    width: 393.0,
  };
}

pub(crate) fn sidebar(s: &mut State) {
  let mut demo = opened(s);

  let scratch = ProjectId::generate();

  apply(
    s,
    &Event::ScratchCreated {
      id: scratch,
      root: "/data/scratch".into(),
    },
  );

  apply(
    s,
    &Event::ThreadCreated {
      id: demo.spare(),
      parent: None,
      pending: false,
      project: scratch,
      title: "Sketch a pricing page".into(),
      worktree: "/data/scratch".into(),
    },
  );

  let flaky = titled(s, "Fix flaky reconnect test");

  apply(s, &Event::ThreadPinned { id: flaky });

  s.fold(named(s, "site").unwrap());
}

pub(crate) fn sidebar_flat(s: &mut State) {
  sidebar(s);
  s.preferences.grouping = Grouping::Flat;
}

pub(crate) fn sidebar_scoped(s: &mut State) {
  sidebar(s);
  s.preferences.project_scope = named(s, "site");
  s.preferences.collapsed_projects.clear();
}

pub(crate) fn sidebar_settled(s: &mut State) {
  let mut demo = opened(s);

  let tidy = titled(s, "Tidy error types");

  let project = s.model.threads()[&tidy].project;

  let (open, settled) = (demo.spare(), demo.spare());

  for (id, title) in [
    (open, "Audit snafu contexts"),
    (settled, "Rename error variants"),
  ] {
    apply(
      s,
      &Event::ThreadCreated {
        id,
        parent: Some(tidy),
        pending: false,
        project,
        title: title.into(),
        worktree: "/data/worktrees/tidy-error-types".into(),
      },
    );
  }

  apply(s, &Event::ThreadClosed { id: settled });

  s.settled = Visibility::Shown;
}

pub(crate) fn triage(s: &mut State) {
  sidebar(s);

  let now = unix_ms();

  for (title, minutes) in [
    ("Tidy error types", 180),
    ("Migrate blog to markdown", 60 * 40),
  ] {
    apply(
      s,
      &Event::ThreadSnoozed {
        id: titled(s, title),
        until: Timestamp::from(now + minutes * 60 * SECOND),
      },
    );
  }

  for title in ["Sketch a pricing page", "Fix og images"] {
    apply(
      s,
      &Event::ThreadArchived {
        id: titled(s, title),
      },
    );
  }

  s.snoozed = Visibility::Shown;

  let undo = Undo::Snoozed(vec![(titled(s, "Tidy error types"), None)]);

  s.triage.offer(undo, now);
}
