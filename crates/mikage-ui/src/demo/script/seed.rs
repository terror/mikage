use super::*;

const SIDEBAR_NEW: &str = "\
let mut rows = threads(s, project);

rows.sort_by_key(|row| (row.status.rank(), Reverse(row.id)));

Reorder::new(rows)
  .key(|row| row.id)
  .spring(motion::GLIDE)";

const SIDEBAR_OLD: &str = "\
let rows = threads(s, project);

Reorder::new(rows)
  .key(|row| row.id)";

const SPLIT_NEW: &str = "\
SplitView::new(main)
  .sidebar(&s.sidebar, |s| &mut s.sidebar, sidebar(s, &k))
  .min(220.0)
  .max(420.0)
  .build(&k)";

const SPLIT_OLD: &str = "\
row()
  .child(sidebar(s, &k).w(WIDTH))
  .child(main)";

fn at(unix_ms: i64) -> u64 {
  u64::try_from(unix_ms).unwrap_or_default()
}

pub(crate) fn automations(
  mikage: ProjectId,
  site: ProjectId,
  now: i64,
) -> Vec<Event> {
  let spec = |project, title: &str, harness: &str, prompt: &str, schedule| {
    AutomationSpec {
      config: BTreeMap::new(),
      harness: harness.parse().unwrap(),
      project,
      prompt: prompt.into(),
      schedule,
      title: title.into(),
    }
  };

  let cron = |expression: &str| Schedule::Cron {
    expression: expression.parse().unwrap(),
  };

  let next = |schedule: &Schedule| schedule.next(Timestamp::from(now), &Utc);

  let [dependencies, commits, links] = [
    AutomationId::generate(),
    AutomationId::generate(),
    AutomationId::generate(),
  ];

  let dependencies_spec = spec(
    mikage,
    "Update dependencies",
    "claude-code",
    "Update outdated crates, run the tests and open a pull request if they \
     pass.",
    cron("0 2 * * *"),
  );

  let commits_spec = AutomationSpec {
    config: [("effort".into(), "medium".into())].into(),
    ..spec(
      mikage,
      "Summarize yesterday's commits",
      "codex",
      "Summarize the commits merged to master yesterday for the changelog.",
      cron("30 9 * * 1-5"),
    )
  };

  let links_spec = spec(
    site,
    "Check for broken links",
    "pi",
    "Crawl the built site and list any links that return an error.",
    Schedule::Interval {
      minutes: NonZeroU32::new(360).unwrap(),
    },
  );

  vec![
    Event::AutomationCreated {
      id: dependencies,
      next: next(&dependencies_spec.schedule),
      spec: dependencies_spec,
      thread: None,
    },
    Event::AutomationCreated {
      id: commits,
      next: next(&commits_spec.schedule),
      spec: commits_spec.clone(),
      thread: None,
    },
    Event::AutomationSkipped {
      id: commits,
      next: next(&commits_spec.schedule),
      reason: "missed a scheduled run because the server was not running at \
               that time"
        .into(),
    },
    Event::AutomationCreated {
      id: links,
      next: next(&links_spec.schedule),
      spec: links_spec,
      thread: None,
    },
    Event::AutomationPaused { id: links },
  ]
}

fn project(stage: &mut Stage, name: &str, at: i64) -> ProjectId {
  let id = ProjectId::generate_at(self::at(at));

  stage.emit(
    Event::ProjectCreated {
      id,
      name: name.into(),
      root: format!("~/src/{name}").into(),
    },
    at,
  );

  id
}

fn replay(stage: &mut Stage, run: RunId, beats: Vec<(u64, Beat)>, at: i64) {
  let mut events = Vec::new();

  for (_, beat) in beats {
    match beat {
      Beat::Change(diffs) => stage.change(run, diffs, at),
      Beat::Update(event) => events.push(event),
      Beat::Ask(_)
      | Beat::Complete
      | Beat::Schedule { .. }
      | Beat::Suggest(_)
      | Beat::Summary(_)
      | Beat::Title(_) => {}
    }
  }

  stage.tail(run, events);
}

pub(crate) fn seed(stage: &mut Stage, now: i64) -> (ThreadId, Vec<RunId>) {
  let builtins = builtins();

  for harness in &builtins {
    stage.emit(
      Event::HarnessProbed {
        harness: harness.name.clone(),
        probe: Probe {
          account: None,
          auth: Vec::new(),
          message: None,
          options: Vec::new(),
          status: ProbeStatus::Ready,
          support: None,
          version: Some("1.0.0".into()),
        },
      },
      now,
    );
  }

  stage.outbox.send(Message::Harnesses(builtins));

  let site = project(stage, "site", now - 30 * 24 * HOUR);

  let mikage = project(stage, "mikage", now - 29 * 24 * HOUR);

  for event in automations(mikage, site, now) {
    stage.emit(event, now);
  }

  for event in history(mikage, now) {
    stage.emit(event, now);
  }

  let [_, _, _, (sidebar, sidebar_session), _] =
    threads(mikage, site).map(|thread| thread.play(stage, now));

  let (_, reconnect_session) = thread(
    stage,
    mikage,
    "Fix flaky reconnect test",
    "claude-code",
    now - 9 * MINUTE,
  );

  let reconnect = start(
    stage,
    reconnect_session,
    "The reconnect test is flaky on CI. Make it deterministic.",
    now - 6 * MINUTE,
  );

  replay(
    stage,
    reconnect,
    [
      thought(
        "The test sleeps 100ms and hopes the listener is bound. Waiting on \
         the bound address removes the race.",
      ),
      tool(
        ToolKind::Read,
        "Read crates/mikage-server/tests/reconnect.rs",
        None,
      ),
      edit(
        "crates/mikage-server/tests/reconnect.rs",
        Some(
          "let server = spawn(address);\n\
           tokio::time::sleep(Duration::from_millis(100)).await;",
        ),
        "let server = spawn(\"127.0.0.1:0\");\nlet address = \
         server.bound().await;",
      ),
    ]
    .concat(),
    now - 2 * MINUTE,
  );

  stage.flush(reconnect, now - 34 * SECOND);

  stage.emit(
    Event::ApprovalRequested {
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
      options: approvals(),
      session: reconnect_session,
      title: "Run cargo test -p mikage-server --test reconnect".into(),
    },
    now - 34 * SECOND,
  );

  stage.scripts.insert(
    reconnect,
    [
      tool(
        ToolKind::Execute,
        "Run cargo test -p mikage-server --test reconnect",
        Some("test reconnect ... ok\n\ntest result: ok. 1 passed; 0 failed"),
      ),
      message(
        "Fixed. The test binds port 0 and waits for the bound address \
         instead of sleeping, so it can't race the accept loop. It passed \
         50 runs in a row.",
      ),
      vec![(300, Beat::Complete)],
    ]
    .concat()
    .into(),
  );

  let working = start(
    stage,
    sidebar_session,
    "Now make rows re-sort when a thread starts waiting, with a spring.",
    now - 2 * MINUTE - 12 * SECOND,
  );

  replay(
    stage,
    working,
    [
      thought("Rows need a stable key per thread so Reorder can track them."),
      plan(&[
        ("Key rows by thread", PlanStatus::Completed),
        ("Sort rows by status", PlanStatus::InProgress),
        ("Run the UI tests", PlanStatus::Pending),
      ]),
      tool(
        ToolKind::Read,
        "Read crates/mikage-ui/src/component/sidebar.rs",
        None,
      ),
      tool(ToolKind::Search, "rg Reorder", None),
      edit(
        "crates/mikage-ui/src/component/sidebar.rs",
        Some(SIDEBAR_OLD),
        SIDEBAR_NEW,
      ),
      message(
        "Rows now sort by status first, so a thread that starts waiting \
         floats to the top of its project. Running the UI tests next.",
      ),
    ]
    .concat(),
    now,
  );

  stage.scripts.insert(
    working,
    [
      thought(
        "Sorting alone makes rows jump. Reorder can animate the move if \
         every row keeps its key across frames.",
      ),
      tool(ToolKind::Search, "rg \"fn rank\" crates/mikage-ui", None),
      tool(
        ToolKind::Read,
        "Read crates/mikage-ui/src/component/status.rs",
        None,
      ),
      edit(
        "crates/mikage-ui/src/component/status.rs",
        Some("      Self::Working => 1,\n      Self::NeedsYou => 2,"),
        "      Self::NeedsYou => 0,\n      Self::Working => 1,",
      ),
      plan(&[
        ("Key rows by thread", PlanStatus::Completed),
        ("Sort rows by status", PlanStatus::Completed),
        ("Run the UI tests", PlanStatus::InProgress),
      ]),
      tool(
        ToolKind::Execute,
        "Run cargo test -p mikage-ui",
        Some("test result: ok. 66 passed; 0 failed"),
      ),
      plan(&[
        ("Key rows by thread", PlanStatus::Completed),
        ("Sort rows by status", PlanStatus::Completed),
        ("Run the UI tests", PlanStatus::Completed),
      ]),
      summary("Sorted waiting threads to the top"),
      message(
        "\n\nThe tests pass. Rows glide to their new place on \
         `motion::GLIDE` when a thread starts waiting, and keep their \
         position while you hover so nothing jumps under the pointer.",
      ),
      vec![(300, Beat::Complete)],
    ]
    .concat()
    .into(),
  );

  (sidebar, vec![working])
}

pub(super) fn start(
  stage: &mut Stage,
  session: SessionId,
  prompt: &str,
  at: i64,
) -> RunId {
  let id = RunId::generate_at(self::at(at));

  let thread = stage.model.sessions()[&session].thread;

  stage.emit(
    Event::RunQueued {
      attachments: Vec::new(),
      fresh: false,
      id,
      origin: Origin::User,
      prompt: prompt.into(),
      steer: false,
      thread,
    },
    at,
  );

  stage.emit(
    Event::RunCheckpointed {
      checkpoint: id.to_string(),
      id,
    },
    at,
  );

  stage.emit(
    Event::RunStarted {
      id,
      prompt: prompt.into(),
      session,
    },
    at,
  );

  id
}

pub(super) fn thread(
  stage: &mut Stage,
  project: ProjectId,
  title: &str,
  harness: &str,
  at: i64,
) -> (ThreadId, SessionId) {
  let harness = harness.parse::<HarnessName>().unwrap();

  let thread = ThreadId::generate_at(self::at(at));

  let session = SessionId::generate_at(self::at(at));

  stage.emit(
    Event::ThreadCreated {
      id: thread,
      parent: None,
      pending: true,
      project,
      title: title.into(),
      worktree: worktree(title),
    },
    at,
  );

  let branch = stage.model.settings().branch_prefix(Some(project)).name(
    title,
    thread,
    |name| stage.model.branch_taken(name),
  );

  stage.emit(
    Event::WorktreeAdded {
      base: Some(BRANCHES[0].into()),
      branch: Some(branch),
      remote: Some(REMOTE.into()),
      thread,
    },
    at,
  );

  stage.emit(
    Event::SessionStarted {
      capabilities: Capabilities::default(),
      harness: harness.clone(),
      id: session,
      native: None,
      since: None,
      thread,
    },
    at,
  );

  stage.emit(
    Event::SessionConfigured {
      id: session,
      options: options(&harness),
    },
    at,
  );

  stage.emit(
    Event::SessionCommands {
      commands: commands(),
      id: session,
    },
    at,
  );

  (thread, session)
}

fn threads(mikage: ProjectId, site: ProjectId) -> [SeedThread; 5] {
  [
    SeedThread {
      beats: [
        thought("There are 41 posts, most with inline styles."),
        tool(ToolKind::Read, "Read src/pages/blog/index.html", None),
        edit(
          "src/content/blog/hello.md",
          None,
          "---\ntitle: Hello\ndate: 2025-03-02\n---\n\nFirst post.",
        ),
        message(
          "Moved all 41 posts to `src/content/blog` with front matter. \
           Old URLs redirect to the new ones.",
        ),
      ]
      .concat(),
      created: 26 * HOUR,
      ended: 25 * HOUR,
      harness: "claude-code",
      project: site,
      prompt: "Move the blog posts from HTML to markdown and keep the URLs.",
      standing: Standing::Settled,
      started: 26 * HOUR - MINUTE,
      title: "Migrate blog to markdown",
      upstream: None,
    },
    SeedThread {
      beats: [
        thought("Three variants only wrap io::Error and differ by message."),
        tool(ToolKind::Read, "Read crates/mikage-ui/src/error.rs", None),
        edit(
          "crates/mikage-ui/src/error.rs",
          Some(
            "  ConfigRead { path: Utf8PathBuf, source: io::Error },\n  \
             LogOpen { path: Utf8PathBuf, source: io::Error },\n  \
             TokenRead { path: Utf8PathBuf, source: io::Error },",
          ),
          "  Io { path: Utf8PathBuf, source: io::Error },",
        ),
        tool(
          ToolKind::Execute,
          "Run cargo clippy --workspace",
          Some("Finished `dev` profile in 4.21s"),
        ),
        summary("Merged the io::Error variants"),
        message(
          "Merged the three variants into one `Io` variant with a path \
           context. Clippy is clean.",
        ),
      ]
      .concat(),
      created: 3 * HOUR + 10 * MINUTE,
      ended: 3 * HOUR + MINUTE,
      harness: "claude-code",
      project: mikage,
      prompt: "Collapse the error variants that only wrap io::Error.",
      standing: Standing::Viewed,
      started: 3 * HOUR + 5 * MINUTE,
      title: "Tidy error types",
      upstream: None,
    },
    SeedThread {
      beats: [
        thought(
          "Safari ignores og images without explicit dimensions and a \
           content type.",
        ),
        tool(ToolKind::Read, "Read src/pages/og/[slug].png.ts", None),
        edit(
          "src/layouts/Base.astro",
          Some("<meta property=\"og:image\" content={image} />"),
          "<meta property=\"og:image\" content={image} />\n\
           <meta property=\"og:image:type\" content=\"image/png\" />\n\
           <meta property=\"og:image:width\" content=\"1200\" />\n\
           <meta property=\"og:image:height\" content=\"630\" />",
        ),
        tool(
          ToolKind::Execute,
          "Run npm run build",
          Some("24 page(s) built in 1.92s"),
        ),
        summary("Sized the og images for Safari"),
        message(
          "Added the image type and size to the og tags. Safari renders \
           the previews now.",
        ),
      ]
      .concat(),
      created: 2 * HOUR + 20 * MINUTE,
      ended: 2 * HOUR + 8 * MINUTE,
      harness: "codex",
      project: site,
      prompt: "The og images render blank on Safari. Fix them.",
      standing: Standing::Viewed,
      started: 2 * HOUR + 15 * MINUTE,
      title: "Fix og images on Safari",
      upstream: None,
    },
    SeedThread {
      beats: [
        thought(
          "The sidebar is a hand-rolled row. SplitView gives resizing and \
           peeking for free.",
        ),
        tool(
          ToolKind::Read,
          "Read crates/rune-kit-core/src/shell/split_view.rs",
          None,
        ),
        tool(ToolKind::Read, "Read crates/mikage-ui/src/view.rs", None),
        tool(ToolKind::Search, "rg RowStatus", None),
        edit("crates/mikage-ui/src/view.rs", Some(SPLIT_OLD), SPLIT_NEW),
        tool(
          ToolKind::Execute,
          "Run cargo test -p mikage-ui",
          Some("test result: ok. 64 passed; 0 failed"),
        ),
        summary("Ported the sidebar to SplitView"),
        message(
          "Done. The sidebar is a `SplitView` now, and rows draw their \
           status through `RowStatus::Other`, so the glyphs match the rest \
           of the app.\n\n```rust\nSplitView::new(main)\n  \
           .sidebar(&s.sidebar, |s| &mut s.sidebar, sidebar(s, &k))\n  \
           .build(&k)\n```\n\nThe pane springs open and keeps its width \
           between launches.",
        ),
      ]
      .concat(),
      created: 40 * MINUTE,
      ended: 31 * MINUTE,
      harness: "claude-code",
      project: mikage,
      prompt: "Port the sidebar to SplitView and draw thread status with our own \
     glyphs.",
      standing: Standing::Viewed,
      started: 38 * MINUTE,
      title: "Port sidebar to SplitView",
      upstream: Some(Upstream {
        ahead: 2,
        behind: 0,
      }),
    },
    SeedThread {
      beats: [
        tool(
          ToolKind::Execute,
          "Run git log --oneline v0.0.9..HEAD",
          Some("1c30c36 Move docs into docs/\n330a80f End sessions first"),
        ),
        edit(
          "NOTES.md",
          None,
          "# 0.1\n\n## mikage-ui\n\n- Threads sort by status\n- Command \
           palette with icons\n\n## mikage-server\n\n- Sessions end before \
           a thread settles",
        ),
        message(
          "Drafted `NOTES.md` with 12 changes grouped by crate. The \
           breaking change to the event log is called out at the top.",
        ),
      ]
      .concat(),
      created: 55 * MINUTE - 30 * SECOND,
      ended: 47 * MINUTE,
      harness: "claude-code",
      project: mikage,
      prompt: "Write release notes for 0.1.",
      standing: Standing::Unread,
      started: 52 * MINUTE,
      title: "Write release notes",
      upstream: None,
    },
  ]
}
