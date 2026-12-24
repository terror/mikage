use super::*;

const EDIT_NEW: &str = "\
fn rows(s: &State, project: ProjectId) -> El {
  let mut rows = threads(s, project);

  rows.sort_by_key(|row| (row.status.rank(), Reverse(row.id)));

  Reorder::new(rows)
    .key(|row| row.id)
    .build()
}";

const EDIT_OLD: &str = "\
fn rows(s: &State, project: ProjectId) -> El {
  let rows = threads(s, project);

  Reorder::new(rows)
    .key(|row| row.id)
    .build()
}";

const FAILED_OUTPUT: &str = "\
```console
Exit code 101
   Compiling mikage-ui v0.1.0
error[E0599]: no method named `rank` found for enum `Status`
   --> crates/mikage-ui/src/component/sidebar.rs:121:39
    |
121 |   rows.sort_by_key(|row| (row.status.rank(), Reverse(row.id)));
    |                                       ^^^^ method not found in `Status`

error: could not compile `mikage-ui` (lib) due to 1 previous error
```";

const LIVE_OUTPUT: &str = "\
```console
   Compiling mikage-ui v0.1.0
    Finished `test` profile [unoptimized + debuginfo] target(s) in 6.38s
     Running unittests src/lib.rs (target/debug/deps/mikage_ui-3f1c)

running 131 tests
test component::activity::tests::label ... ok
test component::change::tests::new ... ok
test component::count::tests::count ... ok
test component::detail::tests::new ... ok
test component::elapsed::tests::prose ... ok
test component::stamp::tests::stamp ... ok
test component::status::tests::of_thread ... ok
test component::step::tests::live ... ok
test component::step::tests::plan ... ok
test component::work_kind::tests::infer ... ok
test state::tests::pin ... ok
```";

const MINIMAP_TURNS: &[(&str, &str)] = &[
  (
    "Why does the server take four seconds to start on a large log?",
    "Every start replays the whole log. Each event is read, decoded and \
     applied to `State` one at a time, and decoding is most of the cost.\n\n\
     - 212,000 events take 3.9 seconds\n\
     - 2.7 seconds of that is decoding\n\
     - Applying them takes 0.6 seconds\n\n\
     The rest is redb reading pages from disk.",
  ),
  (
    "Which events make up most of the log?",
    "Transcript updates, by a wide margin.\n\n\
     | Event | Count | Share |\n\
     | --- | --- | --- |\n\
     | `ItemUpdated` | 171,400 | 81% |\n\
     | `UsageUpdated` | 22,900 | 11% |\n\
     | Everything else | 17,700 | 8% |\n\n\
     Most updates are replaced by a later one for the same item.",
  ),
  (
    "Could we store a snapshot of the state instead?",
    "Yes. Write `State` beside the log every 10,000 events, then replay only \
     what came after it.\n\n\
     1. Open the newest snapshot whose version matches\n\
     2. Replay the events after its sequence\n\
     3. Fall back to the whole log when there is none\n\n\
     The log stays the source of truth, so a lost snapshot costs time, not \
     data.",
  ),
  (
    "Measure it before we commit to that.",
    "With a snapshot 6,000 events old, the same log opens in 0.2 seconds.\n\n\
     ```\nreplay    3.91 s\nsnapshot  0.19 s\n```\n\n\
     Writing one takes 40 milliseconds and 11 MB.",
  ),
  (
    "Write it up as a plan I can review.",
    "The plan is in `etc/snapshots.md`: the format, when one is written, and \
     how an upgrade discards the old ones.",
  ),
];

const MULTILINE: &str = r#"cd /tmp; T=$(($(date +%s)-86400));
f='.hits[]|"\(.points)p \(.num_comments)c id=\(.objectID) | \(.title) | \(.url // "")"'
echo "== top"; curl -s "https://hn.algolia.com/api/v1/search?tags=story&numericFilters=created_at_i>$T&hitsPerPage=30" | jq -r "$f"
echo "== front"; curl -s 'https://hn.algolia.com/api/v1/search?tags=front_page&hitsPerPage=30' | jq -r "$f"
echo "== showhn"; curl -s "https://hn.algolia.com/api/v1/search?tags=show_hn&numericFilters=created_at_i>$T&hitsPerPage=20" | jq -r "$f""#;

const READING_ANSWER: &str = "\
The log is one redb table, and `State` is its projection. \
[store.rs](crates/mikage-storage/src/store.rs:42) commits each event with \
its outbox entries in one transaction.

| Table | Holds | Written by |
| --- | --- | --- |
| `events` | every committed `Event` | `Store::commit` |
| `receipts` | command receipts | `Store::commit` |
| `outbox` | effects to run | `Orchestrator` |

```rust
let mut store = Store::open(&path)?;
store.commit(command, &[Event::ThreadSettled { id }])?;
```

Replay is cheap: see the [redb docs](https://docs.rs/redb) \
and [the benchmark](https://github.com/example/bench).";

const READING_PROMPT: &str = "\
Walk me through how the event log is stored and replayed. I'm reading \
`crates/mikage-storage` for the first time and want to know:

1. Which table holds what, and who writes each one.
2. How `Store::commit` keeps events, receipts and the outbox in one \
transaction.
3. What happens on open when the schema is older than the binary.
4. Why a subscriber replays from a sequence instead of a snapshot.
5. Where `State::apply` rejects an event, and what the caller sees.

Answer with a table for the first question and a short code sample for \
the second. Link the files you cite so I can open them, and keep the \
rest to a few paragraphs. If anything in the storage layer looks wrong \
to you while reading it, say so at the end, but don't change any code \
yet. I'd rather understand it before we touch it, since the migration \
work next week depends on it.";

const READ_OUTPUT: &str = "\
```
118  fn rows(s: &State, project: ProjectId) -> El {
119    let mut rows = threads(s, project);
120
121    rows.sort_by_key(|row| (row.status.rank(), Reverse(row.id)));
```";

const SIDEBAR_PATCH: &str = "\
diff --git a/crates/mikage-ui/src/component/sidebar.rs b/crates/mikage-ui/src/component/sidebar.rs
--- a/crates/mikage-ui/src/component/sidebar.rs
+++ b/crates/mikage-ui/src/component/sidebar.rs
@@ -118,7 +118,9 @@ fn project(s: &State, project: ProjectId) -> El {
 fn rows(s: &State, project: ProjectId) -> El {
-  let rows = threads(s, project);
+  let mut rows = threads(s, project);
+
+  rows.sort_by_key(|row| (row.status.rank(), Reverse(row.id)));
 
   Reorder::new(rows)
     .key(|row| row.id)
     .build()
 }
";

const VIEW_PATCH: &str = "\
diff --git a/crates/mikage-ui/src/view.rs b/crates/mikage-ui/src/view.rs
--- a/crates/mikage-ui/src/view.rs
+++ b/crates/mikage-ui/src/view.rs
@@ -40,6 +40,8 @@ pub(crate) fn view(s: &State, cx: &Cx) -> El {
   let main = thread(s, cx);
 
-  row()
-    .child(sidebar(s, &k).w(WIDTH))
-    .child(main)
+  SplitView::new(main)
+    .sidebar(&s.sidebar, |s| &mut s.sidebar, sidebar(s, &k))
+    .min(220.0)
+    .max(420.0)
+    .build(&k)
 }
";

pub(crate) fn compaction(s: &mut State) {
  fn compacted(id: &str, before: u64, after: u64) -> Item {
    Item::Compaction {
      id: id.into(),
      state: CompactionState::Completed {
        reduction: Some(Reduction { after, before }),
      },
    }
  }

  let mut demo = opened(s);

  let project = s.project().unwrap();

  let now = unix_ms();

  let (thread, session) =
    thread(s, demo.spare(), project, "Cut replay allocations", None);

  Turn::new(
    session,
    "Profile replay on the large log and cut the allocations.",
    14 * MINUTE,
  )
  .completed(
    9 * MINUTE,
    vec![
      tool(
        ToolCallStatus::Completed,
        "Read crates/mikage-storage/src/store.rs",
      ),
      tool(ToolCallStatus::Completed, "Run cargo bench replay"),
      compacted("foo", 182_000, 41_000),
      tool(
        ToolCallStatus::Completed,
        "Edit crates/mikage-storage/src/store.rs",
      ),
      message(
        "Replay now decodes every event into one reused buffer, which \
         removes 212,000 allocations. The large log opens in 2.6 seconds \
         instead of 3.9.",
      ),
    ],
  )
  .play(s, now);

  Turn::new(session, "/compact", 6 * MINUTE)
    .used(
      ContextWindow {
        size: 200_000,
        used: 17_000,
      },
      0.04,
      Tokens::default(),
    )
    .completed(
      6 * MINUTE - 20 * SECOND,
      vec![compacted("bar", 58_000, 17_000)],
    )
    .play(s, now);

  let run = Turn::new(
    session,
    "Now run the whole benchmark suite and compare it with last week.",
    40 * SECOND,
  )
  .play(s, now);

  s.activity.stream(
    run,
    vec![
      tool(ToolCallStatus::Completed, "Run cargo bench"),
      Item::Compaction {
        id: "baz".into(),
        state: CompactionState::Running,
      },
    ]
    .into(),
  );

  s.select(Selection::Thread(thread));
}

fn explained(s: &mut State) -> Demo {
  let mut demo = opened(s);

  let project = s.project().unwrap();

  let (thread, session) =
    thread(s, demo.spare(), project, "Explain the event log", None);

  let run = Turn::new(session, READING_PROMPT, 6 * MINUTE)
    .completed(
      5 * MINUTE,
      vec![
        Item::Plan {
          entries: vec![
            PlanEntry {
              content: "Read the store".into(),
              status: PlanStatus::Completed,
            },
            PlanEntry {
              content: "Read the migrations".into(),
              status: PlanStatus::Completed,
            },
            PlanEntry {
              content: "Write the answer".into(),
              status: PlanStatus::InProgress,
            },
          ],
        },
        tool(
          ToolCallStatus::Completed,
          "Read crates/mikage-storage/src/store.rs",
        ),
        message(READING_ANSWER),
      ],
    )
    .play(s, unix_ms());

  s.select(Selection::Thread(thread));

  s.expanded.insert(format!("run-{run}/plan-0"));

  demo
}

pub(crate) fn failed(s: &mut State) {
  let demo = populate(s);
  s.select(Selection::Thread(demo.failed));
}

pub(crate) fn find(s: &mut State) {
  demo(s);

  s.find_text(Searched::Thread, "spring");

  let hit = s.hits().pop();

  if let Some(find) = s.find_mut() {
    find.current = hit.map(|hit| hit.spot);
  }
}

pub(crate) fn fork(s: &mut State) {
  let mut demo = explained(s);

  let project = s.project().unwrap();

  let source = s.thread().unwrap();

  let forked = s.model.runs_of(source).next().unwrap().0;

  let (fork, session) =
    thread(s, demo.spare(), project, "Explain the event log fork", None);

  apply(
    s,
    &Event::ThreadForked {
      id: fork,
      maker: None,
      run: forked,
    },
  );

  Turn::new(
    session,
    "Now sketch the migration that adds a column to the event table.",
    2 * MINUTE,
  )
  .completed(
    MINUTE,
    vec![message(
      "Add a `Migration::Events` entry that rewrites each stored event, \
       then run `just bless` so the fixture records the new shape.",
    )],
  )
  .play(s, unix_ms());

  s.select(Selection::Thread(fork));
}

pub(crate) fn fork_source(s: &mut State) {
  fork(s);

  let source = s
    .model
    .threads()
    .get(&s.thread().unwrap())
    .and_then(|thread| thread.fork.as_ref())
    .unwrap()
    .thread;

  s.select(Selection::Thread(source));
}

pub(crate) fn fresh(s: &mut State) {
  let mut demo = opened(s);

  let project = s.project().unwrap();

  let (thread, session) =
    thread(s, demo.spare(), project, "Explain the event log", None);

  for turn in [
    Turn::new(session, "What does the event log store?", 9 * MINUTE).completed(
      8 * MINUTE,
      vec![message(
        "Every change to a thread, in order. The server commits an event before it tells anyone about it.",
      )],
    ),
    Turn::new(session, "Add a test for an empty log.", 6 * MINUTE)
      .fresh()
      .completed(
        5 * MINUTE,
        vec![message(
          "Added `replay_empty`. It opens a new store and checks that replaying it gives the default state.",
        )],
      ),
  ] {
    turn.play(s, unix_ms());
  }

  s.select(Selection::Thread(thread));

  s.composed_mut().fresh = true;
}

pub(crate) fn jobs(s: &mut State) {
  woken(s);

  let now = unix_ms();

  let id = session(s, s.thread().unwrap());

  let job = |id: &str, kind, title: &str, started| Job {
    id: id.into(),
    kind,
    started: Some(Timestamp::from(started)),
    title: title.into(),
  };

  apply(
    s,
    &Event::SessionJobs {
      id,
      jobs: vec![
        job(
          "docs",
          JobKind::Command,
          "Serve the docs site",
          now - 4 * MINUTE - 12 * SECOND,
        ),
        job(
          "links",
          JobKind::Subagent,
          "Check every link in the notes",
          now - 48 * SECOND,
        ),
        job(
          "bench",
          JobKind::Command,
          "Run the benchmarks",
          now - 2 * MINUTE - 5 * SECOND,
        ),
      ],
    },
  );
}

pub(crate) fn limited(s: &mut State) {
  let demo = populate(s);

  let now = unix_ms();

  let thread = demo.failed;

  Turn::new(
    session(s, thread),
    "Move the og renderer to its own crate.",
    6 * MINUTE,
  )
  .ended(
    2 * MINUTE,
    RunState::Limited {
      message: "You've hit your session limit".into(),
      resets: Some(Timestamp::from(now + 134 * MINUTE + 30 * SECOND)),
    },
    vec![
      tool(ToolCallStatus::Completed, "Read crates/site/src/og.rs"),
      message("The renderer only needs the title and the theme. Moving it."),
    ],
  )
  .play(s, now);

  apply(
    s,
    &prompted(
      id_at(now - MINUTE),
      thread,
      "Then add a test for long titles",
    ),
  );

  apply(s, &Event::QueuePaused { thread });

  s.select(Selection::Thread(thread));
}

pub(crate) fn minimap(s: &mut State) {
  let mut demo = opened(s);

  let project = s.project().unwrap();

  let (thread, session) =
    thread(s, demo.spare(), project, "Speed up log replay", None);

  let now = unix_ms();

  for (index, (prompt, reply)) in MINIMAP_TURNS.iter().enumerate() {
    let started =
      i64::try_from(MINIMAP_TURNS.len() - index).unwrap() * 3 * MINUTE;

    Turn::new(session, prompt, started)
      .completed(
        started - MINUTE,
        vec![
          tool(
            ToolCallStatus::Completed,
            "Read crates/mikage-storage/src/store.rs",
          ),
          message(reply),
        ],
      )
      .play(s, now);
  }

  s.select(Selection::Thread(thread));
}

pub(crate) fn multiline(s: &mut State) {
  demo(s);

  let thread = s.thread().unwrap();

  apply(
    s,
    &Event::ThreadRenamed {
      id: thread,
      title: "Daily Hacker News digest\nTop stories, front page and Show HN"
        .into(),
    },
  );

  let run = s.model.running(thread).map(|(id, _)| id).unwrap();

  let command = |status: ToolCallStatus, command: &str, output: &str| {
    tool_call(
      ToolKind::Execute,
      status,
      command,
      &json!({ "command": command }),
      output,
    )
  };

  s.activity.stream(
    run,
    vec![
      thought("Pull the last day of stories from the Algolia API."),
      command(ToolCallStatus::Failed, MULTILINE, "jq: error: syntax error"),
      command(ToolCallStatus::Completed, MULTILINE, "== top\n== front"),
      command(ToolCallStatus::Completed, "jq --version", "jq-1.7.1"),
      command(ToolCallStatus::Completed, "date +%s", "1766275200"),
      message("The filter needs its quotes escaped. Retrying."),
      command(ToolCallStatus::Completed, MULTILINE, "== top\n== front"),
      command(ToolCallStatus::Completed, "jq --version", "jq-1.7.1"),
      command(ToolCallStatus::Completed, "date +%s", "1766275200"),
      command(
        ToolCallStatus::Failed,
        MULTILINE,
        "curl: (6) Could not resolve host",
      ),
      command(ToolCallStatus::InProgress, MULTILINE, "== top"),
    ]
    .into(),
  );

  s.expanded.insert(format!("run-{run}/summary-6"));

  s.expanded.insert(format!("run-{run}/tool-9"));
}

pub(crate) fn reading(s: &mut State) {
  explained(s);
}

pub(crate) fn readme(s: &mut State) {
  demo(s);

  let thread = s.thread().unwrap();

  let run = s.model.running(thread).map(|(id, _)| id).unwrap();

  let items = vec![
    thought("Rows need a stable key per thread so Reorder can track them."),
    tool(
      ToolCallStatus::Completed,
      "Read crates/mikage-ui/src/component/sidebar.rs",
    ),
    tool(ToolCallStatus::Completed, "grep Reorder"),
    Item::ToolCall {
      detail: ToolDetail {
        content: vec![ToolContent::Diff {
          new: EDIT_NEW.into(),
          old: Some(EDIT_OLD.into()),
          path: "crates/mikage-ui/src/component/sidebar.rs".into(),
        }],
        kind: ToolKind::Edit,
        ..ToolDetail::default()
      },
      id: "edit".into(),
      status: ToolCallStatus::Completed,
      title: "Edit crates/mikage-ui/src/component/sidebar.rs".into(),
    },
    message(
      "Rows in [sidebar.rs](crates/mikage-ui/src/component/sidebar.rs) now \
       sort by `Status::rank`, so a thread that starts waiting floats to \
       the top of its project:\n\n\
       ```rust\n\
       match self {\n  \
         Self::NeedsYou => 0,\n  \
         Self::Working => 1,\n  \
         _ => 2,\n\
       }\n\
       ```\n\n\
       Running the UI tests before wiring the spring.",
    ),
    tool(ToolCallStatus::InProgress, "Run cargo test -p mikage-ui"),
  ];

  let edit = items
    .iter()
    .position(|item| matches!(item, Item::ToolCall { id, .. } if id == "edit"))
    .unwrap();

  s.activity.stream(run, items.into());

  s.expanded.insert(format!("run-{run}/change-{edit}"));

  apply(
    s,
    &Event::WorktreeChanged {
      files: vec![
        FileChange {
          additions: 3,
          deletions: 1,
          path: "crates/mikage-ui/src/component/sidebar.rs".into(),
        },
        FileChange {
          additions: 5,
          deletions: 3,
          path: "crates/mikage-ui/src/view.rs".into(),
        },
      ],
      thread,
      uncommitted: true,
    },
  );

  s.preferences.inspector = Visibility::Shown;

  s.diff.show(
    thread,
    Scope::Changes,
    &[
      FileDiff {
        additions: 3,
        deletions: 1,
        patch: SIDEBAR_PATCH.into(),
        path: "crates/mikage-ui/src/component/sidebar.rs".into(),
        truncated: false,
      },
      FileDiff {
        additions: 5,
        deletions: 3,
        patch: VIEW_PATCH.into(),
        path: "crates/mikage-ui/src/view.rs".into(),
        truncated: false,
      },
    ],
  );

  s.diff.toggle_all();
}

pub(crate) fn retry(s: &mut State) {
  fn retry(attempt: u32, limit: u32, reason: &str, state: RetryState) -> Item {
    Item::Retry(Retry {
      attempt,
      limit: Some(limit),
      reason: reason.into(),
      state,
    })
  }

  let mut demo = opened(s);

  let project = s.project().unwrap();

  let now = unix_ms();

  let (thread, session) =
    thread(s, demo.spare(), project, "Draft the release notes", None);

  let run = Turn::new(
    session,
    "Draft the release notes from the changelog.",
    12 * MINUTE,
  )
  .completed(
    10 * MINUTE,
    vec![
      retry(2, 10, "HTTP 529 (overloaded)", RetryState::Recovered),
      tool(ToolCallStatus::Completed, "Read CHANGELOG.md"),
      tool(ToolCallStatus::Completed, "Edit docs/releases/0.5.0.md"),
      message(
        "The notes are in docs/releases/0.5.0.md, grouped by what changed \
         for people using the app.",
      ),
    ],
  )
  .play(s, now);

  s.expanded.insert(format!("run-{run}/fold"));

  Turn::new(session, "Add the upgrade steps.", 8 * MINUTE)
    .ended(
      6 * MINUTE,
      RunState::Failed {
        message: "API Error: 529 Overloaded".into(),
      },
      vec![
        tool(ToolCallStatus::Completed, "Read docs/upgrading.md"),
        tool(ToolCallStatus::Completed, "Read docs/releases/0.5.0.md"),
        retry(10, 10, "HTTP 529 (overloaded)", RetryState::Failed),
      ],
    )
    .play(s, now);

  let run = Turn::new(session, "Try the upgrade steps again.", 30 * SECOND)
    .play(s, now);

  s.activity.stream(
    run,
    vec![
      tool(ToolCallStatus::Completed, "Read docs/upgrading.md"),
      retry(
        2,
        10,
        "HTTP 529 (overloaded)",
        RetryState::Retrying { wait: Some(8000) },
      ),
    ]
    .into(),
  );

  s.select(Selection::Thread(thread));
}

pub(crate) fn rewind(s: &mut State) {
  let demo = populate(s);

  s.select(Selection::Thread(demo.failed));

  s.overlays.dialog = s
    .model
    .runs_of(demo.failed)
    .next()
    .map(|(id, _)| Dialog::Rewind(id));
}

pub(crate) fn shell(s: &mut State) {
  let mut demo = opened(s);

  s.mode = Mode::Scene;

  let project = s.project().unwrap();

  let (thread, session) =
    thread(s, demo.spare(), project, "Run the checks", None);

  Turn::new(session, "How do I run the checks?", MINUTE)
    .completed(
      20 * SECOND,
      vec![message(
        "Run everything with:\n\n```sh\njust check\n```\n\nIt takes about \
         eight seconds.",
      )],
    )
    .play(s, unix_ms());

  s.select(Selection::Thread(thread));
}

pub(crate) fn side_chat(s: &mut State) {
  let mut demo = opened(s);

  let source = s.thread().unwrap();

  let Thread {
    project, worktree, ..
  } = s.model.threads()[&source].clone();

  let (side, session) = (demo.spare(), SessionId::generate());

  for event in [
    Event::ThreadCreated {
      id: side,
      parent: Some(source),
      pending: false,
      project,
      title: "Why the log uses redb".into(),
      worktree,
    },
    Event::SideChatStarted { id: side },
    Event::SessionStarted {
      capabilities: Capabilities::default(),
      harness: HarnessName::default_harness(),
      id: session,
      native: None,
      since: None,
      thread: side,
    },
  ] {
    apply(s, &event);
  }

  Turn::new(session, "why did you pick redb?", 2 * MINUTE)
    .completed(
      MINUTE,
      vec![message(
        "Because the log needs one transaction that covers events, their \
         effects and the receipt. redb gives that in a single file, with no \
         C library to build and no server to run.",
      )],
    )
    .play(s, unix_ms());

  s.sides.insert(source, side);
}

pub(crate) fn side_chat_main(s: &mut State) {
  side_chat(s);

  let side = s.side_chat().unwrap();

  s.select(Selection::Thread(side));
}

pub(crate) fn summary(s: &mut State) {
  worklog(s);

  let run = s
    .model
    .runs()
    .iter()
    .rfind(|(_, run)| Some(run.thread) == s.thread())
    .map(|(id, _)| *id)
    .unwrap();

  s.model
    .apply(&Event::StepsSummarized {
      first: 0,
      run,
      summary: "Linked the notes and checked every link".into(),
    })
    .unwrap();

  s.expanded.remove(&format!("run-{run}/group-0"));
}

pub(crate) fn tasks(s: &mut State) {
  let mut demo = populate(s);

  let now = unix_ms();

  let (parent, session) = thread(
    s,
    ThreadId::generate_at((now - 8 * MINUTE).unsigned_abs()),
    demo.project,
    "Speed up replay",
    None,
  );

  let parent_run = Turn::new(
    session,
    "Split the replay work across agents, one per bottleneck.",
    8 * MINUTE,
  )
  .completed(
    7 * MINUTE + 40 * SECOND,
    vec![message(
      "Started five tasks, one per bottleneck. I'll pick up each result \
       as it lands.",
    )],
  )
  .play(s, now);

  let children = [
    (
      "Profile replay allocations",
      "claude-code",
      7 * MINUTE + 30 * SECOND,
      None,
      None,
    ),
    (
      "Benchmark the redb flush",
      "codex",
      7 * MINUTE + 20 * SECOND,
      None,
      None,
    ),
    (
      "Drop the state clone per commit",
      "claude-code",
      7 * MINUTE + 10 * SECOND,
      Some((
        3 * MINUTE,
        RunState::Completed {
          stop_reason: StopReason::EndTurn,
        },
        vec![message(
          "`Store::commit` now applies each event to the live state in \
           place and only clones on rollback. Replaying 10k events drops \
           from 412 ms to 96 ms.",
        )],
      )),
      Some(TaskOutcome::Completed {
        result: "`Store::commit` now applies each event to the live state \
                 in place and only clones on rollback. Replaying 10k events \
                 drops from 412 ms to 96 ms."
          .into(),
      }),
    ),
    (
      "Port the fixtures to v3",
      "codex",
      7 * MINUTE,
      Some((
        5 * MINUTE + 48 * SECOND,
        RunState::Failed {
          message: "3 fixtures no longer parse".into(),
        },
        Vec::new(),
      )),
      Some(TaskOutcome::Failed {
        message: "3 fixtures no longer parse".into(),
      }),
    ),
    (
      "Rewrite the snapshot format",
      "codex",
      6 * MINUTE + 50 * SECOND,
      Some((
        6 * MINUTE + 9 * SECOND,
        RunState::Completed {
          stop_reason: StopReason::Cancelled,
        },
        Vec::new(),
      )),
      Some(TaskOutcome::Cancelled),
    ),
  ];

  let mut ids = Vec::new();

  for (title, harness, started, end, state) in children {
    let (child, session) = thread_on(
      s,
      demo.spare(),
      demo.project,
      title,
      Some(parent),
      harness.parse().unwrap(),
    );

    let run = Turn {
      end,
      ..Turn::new(session, title, started)
    }
    .play(s, now);

    let id = TaskId::generate();

    apply(
      s,
      &Event::TaskCreated {
        child,
        id,
        parent,
        parent_run: Some(parent_run),
        run,
        title: title.into(),
      },
    );

    if let Some(state) = state {
      apply(
        s,
        &Event::TaskEnded {
          id,
          state,
          wake: None,
        },
      );
    }

    ids.push((id, run, session));
  }

  let (_, working, _) = ids[0];

  s.activity.stream(
    working,
    vec![
      thought("Replay spends most of its time in allocation."),
      tool(
        ToolCallStatus::Completed,
        "Read crates/mikage-storage/src/store.rs",
      ),
      tool(ToolCallStatus::InProgress, "Run cargo bench --bench replay"),
    ]
    .into(),
  );

  let (_, _, waiting) = ids[1];

  apply(
    s,
    &Event::ApprovalRequested {
      detail: ToolDetail::default(),
      id: ApprovalId::generate(),
      input: false,
      options: Vec::new(),
      session: waiting,
      title: "Run cargo bench -p mikage-storage".into(),
    },
  );

  let (done, _, _) = ids[2];

  Turn::new(session, "Task finished.", 3 * MINUTE)
    .origin(Origin::Task { task: done })
    .completed(
      2 * MINUTE + 40 * SECOND,
      vec![message(
        "That removes the biggest cost. Waiting on the profile before \
         touching the flush path.",
      )],
    )
    .play(s, now);

  s.select(Selection::Thread(parent));
}

pub(crate) fn thinking(s: &mut State) {
  let demo = populate(s);
  s.select(Selection::Thread(demo.bench));
}

pub(crate) fn tools(s: &mut State) {
  demo(s);

  let thread = s.thread().unwrap();

  let run = s.model.running(thread).map(|(id, _)| id).unwrap();

  s.activity.stream(
    run,
    vec![
      thought("Rows need a stable key per thread so Reorder can track them."),
      tool_call(
        ToolKind::Read,
        ToolCallStatus::Completed,
        "Read crates/mikage-ui/src/component/sidebar.rs",
        &json!({
          "file_path": "crates/mikage-ui/src/component/sidebar.rs",
          "limit": 4,
          "offset": 118,
        }),
        READ_OUTPUT,
      ),
      tool_call(
        ToolKind::Search,
        ToolCallStatus::Completed,
        "grep fn rank",
        &json!({"path": "crates/mikage-ui/src", "pattern": "fn rank"}),
        "No matches found",
      ),
      tool_call(
        ToolKind::Other,
        ToolCallStatus::Completed,
        "mcp__mikage__read_thread",
        &json!({"thread": "Tidy error types"}),
        "Merged three variants into `Io` with a path context.",
      ),
      message(
        "`Status` has no `rank` yet. Adding it so waiting threads sort \
         first, then running the UI tests.",
      ),
      tool_call(
        ToolKind::Execute,
        ToolCallStatus::Failed,
        "cargo test -p mikage-ui sidebar",
        &json!({"command": "cargo test -p mikage-ui sidebar"}),
        FAILED_OUTPUT,
      ),
      tool_call(
        ToolKind::Execute,
        ToolCallStatus::InProgress,
        "cargo test -p mikage-ui",
        &json!({"command": "cargo test -p mikage-ui"}),
        LIVE_OUTPUT,
      ),
    ]
    .into(),
  );

  s.expanded.insert(format!("run-{run}/tool-5"));

  s.expanded.insert(format!("run-{run}/tool-6"));
}

pub(crate) fn woken(s: &mut State) {
  demo(s);

  let thread = titled(s, "Write release notes");

  let session = session(s, thread);

  s.select(Selection::Thread(thread));

  let now = unix_ms();

  Turn::new(
    session,
    "Run the full test suite in the background. When it finishes, add the \
    result to the notes.",
    9 * MINUTE,
  )
  .completed(
    8 * MINUTE,
    vec![
      tool(
        ToolCallStatus::Completed,
        "Run cargo nextest run --workspace",
      ),
      message(
        "The suite is running in the background. I'll add the result to the \
        notes when it finishes.",
      ),
    ],
  )
  .play(s, now);

  Turn::new(
    session,
    "Background command \"Run the full test suite\" completed (exit code 0)",
    4 * MINUTE,
  )
  .origin(Origin::Harness)
  .completed(
    3 * MINUTE,
    vec![
      tool(ToolCallStatus::Completed, "Edit NOTES.md"),
      message(
        "The suite passed: 492 tests, none skipped. I added the result to \
         NOTES.md.",
      ),
    ],
  )
  .play(s, now);
}

pub(crate) fn worklog(s: &mut State) {
  demo(s);

  let thread = titled(s, "Write release notes");

  let session = session(s, thread);

  s.select(Selection::Thread(thread));

  let now = unix_ms();

  let run = Turn::new(
    session,
    "Link the notes from the README, then check every link.",
    3 * MINUTE,
  )
  .completed(
    2 * MINUTE,
    vec![
      thought("The README has no changelog section yet."),
      Item::ToolCall {
        detail: ToolDetail {
          kind: ToolKind::Read,
          locations: vec!["README.md".into()],
          ..ToolDetail::default()
        },
        id: "read".into(),
        status: ToolCallStatus::Completed,
        title: "Read README.md".into(),
      },
      Item::ToolCall {
        detail: ToolDetail {
          content: vec![ToolContent::Diff {
            new: "# mikage\n\n## Changelog\n\nSee [NOTES.md](NOTES.md).\n"
              .into(),
            old: Some("# mikage\n".into()),
            path: "/data/worktrees/write-release-notes/README.md".into(),
          }],
          kind: ToolKind::Edit,
          ..ToolDetail::default()
        },
        id: "edit".into(),
        status: ToolCallStatus::Completed,
        title: "Edit README.md".into(),
      },
      tool(ToolCallStatus::Completed, "Run lychee README.md NOTES.md"),
      tool(ToolCallStatus::Completed, "notify"),
      message(
        "README.md links NOTES.md under **Changelog**; all 14 links resolve.",
      ),
    ],
  )
  .play(s, now);

  s.expanded.insert(format!("run-{run}/fold"));

  s.expanded.insert(format!("run-{run}/group-0"));
}
