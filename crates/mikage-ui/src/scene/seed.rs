use super::*;

pub(super) fn apply(s: &mut State, event: &Event) {
  s.model.apply(event).unwrap();
}

pub(super) fn apply_at(s: &mut State, event: &Event, at: i64) {
  s.model.apply_at(event, Some(Timestamp::from(at))).unwrap();
}

pub(super) fn builtins(s: &mut State) {
  s.builtins = [
    ("antigravity", "Antigravity", "agy", &["acp"][..]),
    (
      "claude-code",
      "Claude",
      "npx",
      &["-y", "@agentclientprotocol/claude-agent-acp"][..],
    ),
    (
      "codex",
      "Codex",
      "npx",
      &["-y", "@agentclientprotocol/codex-acp"][..],
    ),
    ("cursor", "Cursor", "cursor-agent", &["acp"][..]),
    ("fx", "fx", "fx", &["acp"][..]),
    ("kiro", "Kiro", "kiro-cli", &["acp"][..]),
    ("opencode", "OpenCode", "opencode", &["acp"][..]),
    ("pi", "Pi", "pi", &["--mode", "rpc"][..]),
  ]
  .into_iter()
  .map(|(name, label, program, args)| HarnessInfo {
    args: args.iter().map(ToString::to_string).collect(),
    builtin: true,
    label: label.into(),
    program: program.into(),
    ..HarnessInfo::local(name.parse().unwrap())
  })
  .collect();

  s.list_harnesses();
}

pub(super) fn id_at(at: i64) -> RunId {
  RunId::generate_at(at.unsigned_abs())
}

pub(crate) fn list_branches(s: &mut State, project: ProjectId) {
  s.branches.insert(
    project,
    Listing::Ready(Branches {
      current: Some("main".into()),
      default: Some("main".into()),
      names: demo::script::BRANCHES.map(Into::into).to_vec(),
      occupied: Vec::new(),
    }),
  );
}

pub(super) fn message(text: &str) -> Item {
  Item::Message { text: text.into() }
}

pub(super) fn named(s: &State, name: &str) -> Option<ProjectId> {
  s.model
    .projects()
    .iter()
    .find(|(_, project)| project.name == name)
    .map(|(id, _)| *id)
}

pub(super) fn opened(s: &mut State) -> Demo {
  let demo = populate(s);
  s.select(Selection::Thread(demo.main));
  demo
}

pub(super) fn populate(s: &mut State) -> Demo {
  let now = unix_ms();

  s.machine = Some(demo::script::machine());

  builtins(s);

  probed(s);

  let mikage = ProjectId::generate();

  let site = ProjectId::generate();

  apply(
    s,
    &Event::ProjectCreated {
      id: site,
      name: "site".into(),
      root: "/src/site".into(),
    },
  );

  apply(
    s,
    &Event::ProjectCreated {
      id: mikage,
      name: "mikage".into(),
      root: "/src/mikage".into(),
    },
  );

  let mut ids = (0..8)
    .map(|_| ThreadId::generate_at(now.unsigned_abs()))
    .collect::<Vec<ThreadId>>();

  ids.sort();

  let mut ids = ids.into_iter();

  let spares = (1..=8)
    .map(|later| ThreadId::generate_at(now.unsigned_abs() + later))
    .collect::<Vec<ThreadId>>()
    .into_iter();

  let mut thread = |s: &mut State, project, title, parent| {
    thread(s, ids.next().unwrap(), project, title, parent)
  };

  let (_, tidy_session) = thread(s, mikage, "Tidy error types", None);
  let (blog, blog_session) = thread(s, site, "Migrate blog to markdown", None);
  let (og, og_session) = thread(s, site, "Fix og images", None);
  let (notes, notes_session) = thread(s, mikage, "Write release notes", None);
  let (bench, bench_session) = thread(s, mikage, "Bench log replay", None);
  let (reconnect, reconnect_session) =
    thread(s, mikage, "Fix flaky reconnect test", None);
  let (sidebar, sidebar_session) =
    thread(s, mikage, "Port sidebar to SplitView", None);
  let (profile, profile_session) =
    thread(s, mikage, "Profile replay allocations", Some(bench));

  let profile_run = Turn::new(
    profile_session,
    "Profile allocations during log replay and report the top three sites.",
    20 * MINUTE,
  )
  .completed(
    14 * MINUTE,
    vec![message("Most allocations come from cloning transcripts.")],
  )
  .play(s, now);

  Turn::new(
    tidy_session,
    "Collapse the error variants that only wrap io::Error.",
    125 * MINUTE,
  )
  .completed(
    122 * MINUTE,
    vec![
      tool(
        ToolCallStatus::Completed,
        "Read crates/mikage-ui/src/error.rs",
      ),
      tool(
        ToolCallStatus::Completed,
        "Edit crates/mikage-ui/src/error.rs",
      ),
      message("Merged three variants into `Io` with a path context."),
    ],
  )
  .play(s, now);

  Turn::new(
    blog_session,
    "Move the blog posts from HTML to markdown.",
    9 * MINUTE,
  )
  .ended(
    3 * MINUTE,
    RunState::Completed {
      stop_reason: StopReason::Cancelled,
    },
    vec![
      thought("There are 41 posts, most with inline styles."),
      tool(ToolCallStatus::Completed, "Read posts/index.html"),
      tool(ToolCallStatus::Completed, "Edit posts/first.md"),
    ],
  )
  .play(s, now);

  Turn::new(
    og_session,
    "The og images render blank on Safari. Fix them.",
    25 * MINUTE,
  )
  .ended(
    25 * MINUTE - 12 * SECOND,
    RunState::Failed {
      message: "harness exited with status 1: could not find Cargo.toml \
                in /src/site"
        .into(),
    },
    vec![tool(ToolCallStatus::Failed, "Run cargo build")],
  )
  .play(s, now);

  Turn::new(notes_session, "Write release notes for 0.1.", 14 * MINUTE)
    .completed(
      12 * MINUTE,
      vec![
        tool(
          ToolCallStatus::Completed,
          "Run git log --oneline v0.0.9..HEAD",
        ),
        message("Drafted NOTES.md with 12 changes grouped by crate."),
      ],
    )
    .used(
      ContextWindow {
        size: 200_000,
        used: 164_000,
      },
      1.84,
      Tokens {
        cache_read: 148_200,
        cache_write: 12_400,
        input: 1_300,
        output: 2_100,
        reasoning: 0,
      },
    )
    .play(s, now);

  apply(
    s,
    &Event::SessionCommands {
      commands: demo::script::commands(),
      id: notes_session,
    },
  );

  let bench_run = Turn::new(
    bench_session,
    "Benchmark replaying a 50k event log.",
    48 * SECOND,
  )
  .play(s, now);

  let reconnect_run = Turn::new(
    reconnect_session,
    "The reconnect test is flaky on CI. Make it deterministic.",
    61 * SECOND,
  )
  .play(s, now);

  let items = vec![
    thought("The test sleeps 100ms and hopes the listener is bound."),
    tool(
      ToolCallStatus::Completed,
      "Read crates/mikage-server/tests/reconnect.rs",
    ),
    tool(
      ToolCallStatus::Completed,
      "Edit crates/mikage-server/tests/reconnect.rs",
    ),
  ];

  for (index, item) in items.iter().cloned().enumerate() {
    apply(
      s,
      &Event::ItemUpdated {
        index,
        item,
        run: reconnect_run,
      },
    );
  }

  s.activity.stream(reconnect_run, items.into());

  apply(
    s,
    &Event::ApprovalRequested {
      detail: ToolDetail {
        input: Some(
          json!({"command": "cargo test -p mikage-server --test reconnect"})
            .to_string(),
        ),
        kind: ToolKind::Execute,
        ..ToolDetail::default()
      },
      id: ApprovalId::generate(),
      input: false,
      options: demo::script::approvals(),
      session: reconnect_session,
      title: "Run cargo test -p mikage-server --test reconnect".into(),
    },
  );

  Turn::new(
    sidebar_session,
    "Port the sidebar to SplitView and draw thread status with our own \
     glyphs.",
    10 * MINUTE,
  )
  .completed(
    7 * MINUTE - 5 * SECOND,
    vec![
      thought(
        "The sidebar is a hand-rolled column. SplitView gives \
         resizing and peeking for free.",
      ),
      tool(
        ToolCallStatus::Completed,
        "Read crates/rune-kit-core/src/shell/split_view.rs",
      ),
      tool(
        ToolCallStatus::Completed,
        "Read crates/mikage-ui/src/view.rs",
      ),
      tool(ToolCallStatus::Completed, "grep RowStatus"),
      message(
        "`RowStatus::Other` already takes a custom glyph, so the rows \
         can keep their layout.",
      ),
      tool(
        ToolCallStatus::Completed,
        "Edit crates/mikage-ui/src/view.rs",
      ),
      tool(ToolCallStatus::Completed, "Run cargo test -p mikage-ui"),
      message(
        "Done. [sidebar.rs](crates/mikage-ui/src/sidebar.rs) is a \
         `SplitView` now, and rows draw their status through \
         `RowStatus::Other`, so the glyphs match the rest of the app.\n\n\
         ```rust\n\
         SplitView::new(main)\n  \
           .sidebar(&s.sidebar, |s| &mut s.sidebar, sidebar(s, &k))\n  \
           .build(&k)\n\
         ```\n\n\
         The pane springs open on `GLIDE` and keeps its width between \
         launches.",
      ),
    ],
  )
  .used(
    ContextWindow {
      size: 200_000,
      used: 68_000,
    },
    0.42,
    Tokens {
      cache_read: 57_600,
      cache_write: 6_900,
      input: 1_100,
      output: 2_400,
      reasoning: 0,
    },
  )
  .play(s, now);

  let sidebar_run = Turn::new(
    sidebar_session,
    "Now make rows re-sort when a thread starts waiting, with a spring.",
    4 * MINUTE + 12 * SECOND,
  )
  .play(s, now);

  s.activity.stream(
    bench_run,
    vec![thought("A 50k log should replay in well under a second.")].into(),
  );

  s.activity.stream(
    sidebar_run,
    vec![
      thought("Rows need a stable key per thread so Reorder can track them."),
      Item::Plan {
        entries: vec![
          PlanEntry {
            content: "Key rows by thread".into(),
            status: PlanStatus::Completed,
          },
          PlanEntry {
            content: "Sort rows by status".into(),
            status: PlanStatus::InProgress,
          },
          PlanEntry {
            content: "Run the UI tests".into(),
            status: PlanStatus::Pending,
          },
        ],
      },
      tool(
        ToolCallStatus::Completed,
        "Read crates/mikage-ui/src/sidebar.rs",
      ),
      tool(ToolCallStatus::Completed, "grep Reorder"),
      Item::ToolCall {
        detail: ToolDetail {
          content: vec![ToolContent::Diff {
            new: "rows.sort_by_key(|row| row.status);\nReorder::new(rows)"
              .into(),
            old: Some("Reorder::new(rows)".into()),
            path: "crates/mikage-ui/src/sidebar.rs".into(),
          }],
          kind: ToolKind::Edit,
          ..ToolDetail::default()
        },
        id: "edit".into(),
        status: ToolCallStatus::Completed,
        title: "Edit crates/mikage-ui/src/sidebar.rs".into(),
      },
      message(
        "Rows now sort by status first, so a thread that starts waiting \
         floats to the top of its project. Running the UI tests before \
         wiring the spring.",
      ),
      tool(ToolCallStatus::InProgress, "Run cargo test -p mikage-ui"),
    ]
    .into(),
  );

  let task = TaskId::generate();

  apply(
    s,
    &Event::TaskCreated {
      child: profile,
      id: task,
      parent: bench,
      parent_run: Some(bench_run),
      run: profile_run,
      title: "Profile replay allocations".into(),
    },
  );

  apply(
    s,
    &Event::TaskEnded {
      id: task,
      state: TaskOutcome::Completed {
        result: "Most allocations come from cloning transcripts.".into(),
      },
      wake: None,
    },
  );

  let asked = s
    .model
    .pending_approvals()
    .map(|(id, _)| id)
    .collect::<Vec<ApprovalId>>();

  for approval in asked {
    s.activity.ask(approval, now - 34 * SECOND);
  }

  let read = s
    .model
    .threads()
    .keys()
    .filter(|thread| ![notes, og, blog].contains(thread))
    .filter_map(|thread| {
      s.model.unread(*thread).map(|run| Event::ThreadViewed {
        run,
        thread: *thread,
      })
    })
    .collect::<Vec<Event>>();

  for event in read {
    apply(s, &event);
  }

  apply(
    s,
    &Event::WorktreeChanged {
      files: vec![
        FileChange {
          additions: 3,
          deletions: 1,
          path: "src/sidebar.rs".into(),
        },
        FileChange {
          additions: 4,
          deletions: 0,
          path: "src/split_view.rs".into(),
        },
      ],
      thread: sidebar,
      uncommitted: true,
    },
  );

  Demo {
    approval: reconnect,
    bench,
    failed: og,
    main: sidebar,
    project: mikage,
    spares,
  }
}

pub(crate) fn prompted(id: RunId, thread: ThreadId, prompt: &str) -> Event {
  Event::RunQueued {
    attachments: Vec::new(),
    fresh: false,
    id,
    origin: Origin::User,
    prompt: prompt.into(),
    steer: false,
    thread,
  }
}

pub(super) fn session(s: &State, thread: ThreadId) -> SessionId {
  s.model
    .sessions()
    .iter()
    .find(|(_, session)| session.thread == thread)
    .map(|(id, _)| *id)
    .unwrap()
}

pub(super) fn thought(text: &str) -> Item {
  Item::Thought { text: text.into() }
}

pub(super) fn thread(
  s: &mut State,
  thread: ThreadId,
  project: ProjectId,
  title: &str,
  parent: Option<ThreadId>,
) -> (ThreadId, SessionId) {
  thread_on(
    s,
    thread,
    project,
    title,
    parent,
    HarnessName::default_harness(),
  )
}

pub(super) fn thread_on(
  s: &mut State,
  thread: ThreadId,
  project: ProjectId,
  title: &str,
  parent: Option<ThreadId>,
  harness: HarnessName,
) -> (ThreadId, SessionId) {
  let session = SessionId::generate();

  apply(
    s,
    &Event::ThreadCreated {
      id: thread,
      parent,
      pending: true,
      project,
      title: title.into(),
      worktree: format!(
        "/data/worktrees/{}",
        title.to_lowercase().replace(' ', "-")
      )
      .into(),
    },
  );

  let branch = s.model.settings().branch_prefix(Some(project)).name(
    title,
    thread,
    |name| s.model.branch_taken(name),
  );

  apply(
    s,
    &Event::WorktreeAdded {
      base: Some("main".into()),
      branch: Some(branch),
      remote: Some("origin".into()),
      thread,
    },
  );

  apply(
    s,
    &Event::SessionStarted {
      capabilities: Capabilities::default(),
      harness,
      id: session,
      native: None,
      since: None,
      thread,
    },
  );

  (thread, session)
}

pub(crate) fn titled(s: &State, title: &str) -> ThreadId {
  s.model
    .threads()
    .iter()
    .find(|(_, thread)| thread.title == title)
    .map(|(id, _)| *id)
    .unwrap()
}

pub(super) fn tool(status: ToolCallStatus, title: &str) -> Item {
  Item::ToolCall {
    detail: ToolDetail::default(),
    id: title.into(),
    status,
    title: title.into(),
  }
}

pub(super) fn tool_call(
  kind: ToolKind,
  status: ToolCallStatus,
  title: &str,
  input: &Value,
  output: &str,
) -> Item {
  Item::ToolCall {
    detail: ToolDetail {
      content: vec![ToolContent::Text {
        text: output.into(),
      }],
      input: Some(input.to_string()),
      kind,
      locations: Vec::new(),
    },
    id: title.into(),
    status,
    title: title.into(),
  }
}
