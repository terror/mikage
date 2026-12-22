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

const MINUTE: i64 = 60_000;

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

pub(crate) const SCENES: &[Scene] = &[
  ("approval", |s| detached(s, approval)),
  ("archive", |s| detached(s, archive)),
  ("attachments", |s| detached(s, attachments)),
  ("automation-setup", |s| detached(s, automation_setup)),
  ("automation-thread", |s| detached(s, automation_thread)),
  ("automations", |s| detached(s, automations)),
  ("automations-empty", |s| detached(s, automations_empty)),
  ("automations-picker", |s| detached(s, automations_picker)),
  ("commit", |s| detached(s, commit)),
  ("commit-generating", |s| detached(s, commit_generating)),
  ("defaults", |s| detached(s, defaults)),
  ("delete-confirm", |s| detached(s, delete_confirm)),
  ("demo", |s| detached(s, demo)),
  ("diff-error", |s| detached(s, diff_error)),
  ("empty", |s| detached(s, empty)),
  ("failed", |s| detached(s, failed)),
  ("find", |s| detached(s, find)),
  ("fork", |s| detached(s, fork)),
  ("fork-source", |s| detached(s, fork_source)),
  ("hero", |s| detached(s, hero)),
  ("inbox", |s| detached(s, inbox)),
  ("inspector", |s| detached(s, inspector)),
  ("jobs", |s| detached(s, jobs)),
  ("keybindings", |s| detached(s, keybindings)),
  ("launcher", |s| detached(s, launcher)),
  ("loading", |s| detached(s, loading)),
  ("machine", |s| detached(s, machine)),
  ("multiline", |s| detached(s, multiline)),
  ("no-turns", |s| detached(s, no_turns)),
  ("palette", |s| detached(s, palette)),
  ("palette-projects", |s| detached(s, palette_projects)),
  ("paused", |s| detached(s, paused)),
  ("permissions", |s| detached(s, permissions)),
  ("picker", |s| detached(s, picker)),
  ("picker-setup", |s| detached(s, picker_setup)),
  ("provider-add", |s| detached(s, provider_add)),
  ("provider-edit", |s| detached(s, provider_edit)),
  ("providers", |s| detached(s, providers)),
  ("pull-request", |s| detached(s, pull_request)),
  ("push-failed", |s| detached(s, push_failed)),
  ("question", |s| detached(s, question)),
  ("question-answered", |s| detached(s, question_answered)),
  ("question-input", |s| detached(s, question_input)),
  ("queued", |s| detached(s, queued)),
  ("reading", |s| detached(s, reading)),
  ("readme", |s| detached(s, readme)),
  ("remove-confirm", |s| detached(s, remove_confirm)),
  ("rewind", |s| detached(s, rewind)),
  ("settings", |s| detached(s, settings)),
  ("settled", |s| detached(s, settled)),
  ("sheet", |s| detached(s, sheet)),
  ("sidebar", |s| detached(s, sidebar)),
  ("sidebar-flat", |s| detached(s, sidebar_flat)),
  ("sidebar-scoped", |s| detached(s, sidebar_scoped)),
  ("sidebar-settled", |s| detached(s, sidebar_settled)),
  ("signed-out", |s| detached(s, signed_out)),
  ("slash", |s| detached(s, slash)),
  ("stress", |s| detached(s, stress)),
  ("stress-approval", |s| detached(s, stress_approval)),
  ("summary", |s| detached(s, summary)),
  ("tasks", |s| detached(s, tasks)),
  ("terminal", |s| detached(s, terminal)),
  ("terminal-close", |s| detached(s, terminal_close)),
  ("terminal-scrollback", |s| detached(s, terminal_scrollback)),
  ("terminal-split", |s| detached(s, terminal_split)),
  ("thinking", |s| detached(s, thinking)),
  ("threads", |s| detached(s, threads)),
  ("tool-diff", |s| detached(s, tool_diff)),
  ("tools", |s| detached(s, tools)),
  ("triage", |s| detached(s, triage)),
  ("turn", |s| detached(s, turn)),
  ("usage", |s| detached(s, usage)),
  ("usage-empty", |s| detached(s, usage_empty)),
  ("usage-limits", |s| detached(s, usage_limits)),
  ("woken", |s| detached(s, woken)),
  ("worklog", |s| detached(s, worklog)),
  ("worktrees", |s| detached(s, worktrees)),
];

const SECOND: i64 = 1000;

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

const STRESS_COMMAND: &str = "bash -lc 'for f in $(git ls-files); do\n  wc -l \"$f\"\ndone | sort -n | tail -50'";

const STRESS_MARKDOWN: &str = "\
# A heading that is extremely long and keeps going well past the width of the transcript column

| Column one | Column two | Column three | Column four | Column five | Column six | Column seven |
| --- | --- | --- | --- | --- | --- | --- |
| a very long cell value | another very long cell value | 12345678901234567890 | 日本語のセル | 🚀🔥 | x | Supercalifragilisticexpialidocious |
| short | | 0 | مرحبا | ñ | y | z |

- level one
  - level two
    - level three
      - level four with a very long line that keeps going and going until it has to wrap at least once or twice
1. first
   1. nested numbered item
2. second

```rust
let value = \"a very long line of code that goes way beyond the width of the code block and should scroll rather than overflow\"; // trailing comment
```

See [https://example.com/a/very/long/path/that/keeps/going/and/going/forever/and/ever/index.html?query=string&and=more](https://example.com/a/very/long/path) \
and https://example.com/another/extremely/long/bare/url/without/any/spaces/at/all/whatsoever/just/slashes.

Inline `SomeVeryLongTypeNameThatKeepsGoingAndGoingWithoutBreaks::method_name_that_is_also_long` code.

> A block quote with enough text in it to wrap across several lines of the transcript column, just to be sure it wraps.";

const STRESS_PATH: &str = "/Users/someone/src/very/deeply/nested/directory/structure/that/keeps/going/and/going/file_with_a_really_long_name_that_never_ends.rs";

const STRESS_TITLES: &[&str] = &[
  STRESS_WORD,
  "cargo test --workspace \\\n  --features foo,bar \\\n  -- --nocapture --test-threads 1",
  "修复侧边栏在窄窗口中溢出的问题，并确保所有标题都能正确截断显示",
  "إصلاح تجاوز الشريط الجانبي في النوافذ الضيقة جدا",
  "🚀🔥✨ Ship the 🎉 release 👩‍👩‍👧‍👦 with flags 🇯🇵🇺🇸",
  "Z̤͔ͧ̑̓ä͖̭̈̇lͮ̒ͫǫ̗͎ͫ text with combining marks ñ é ü",
  "",
  "Refactor the entire orchestration layer so that every effect is retried with exponential backoff and jitter, then document it",
  STRESS_PATH,
  "Fix it",
];

const STRESS_WORD: &str = "Supercalifragilisticexpialidocious_and_then_some_more_characters_without_any_breaks_whatsoever";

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

type Scene = (&'static str, fn(&mut State));

struct Demo {
  approval: ThreadId,
  bench: ThreadId,
  failed: ThreadId,
  main: ThreadId,
  project: ProjectId,
}

pub(crate) fn approval(s: &mut State) {
  let demo = populate(s);
  s.select(Selection::Thread(demo.approval));
}

pub(crate) fn archive(s: &mut State) {
  triage(s);
  s.modal = Some(Modal::Settings(Pane::Archive));
}

fn ask(s: &mut State, input: bool, options: Vec<ApprovalOption>) {
  approval(s);

  let (id, approval) = s.pending(s.thread().unwrap()).unwrap();

  let session = approval.session;

  apply(
    s,
    &Event::ApprovalResolved {
      id,
      response: ApprovalResponse::Declined,
    },
  );

  let run = running(s, session);

  let items = s.streams[&run].items().to_vec();

  for (index, item) in items.into_iter().enumerate() {
    apply(s, &Event::ItemUpdated { index, item, run });
  }

  apply(
    s,
    &Event::ApprovalRequested {
      detail: ToolDetail::default(),
      id: ApprovalId::generate(),
      input,
      options,
      session,
      title: "Which port should the reconnect test listen on?".into(),
    },
  );
}

pub(crate) fn attachments(s: &mut State) {
  demo(s);

  let project = s.project().unwrap();

  let (thread, session) =
    thread(s, ThreadId::generate(), project, "Match the hero", None);

  let attachment = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icon.png")
    .parse::<Attachment>()
    .unwrap();

  let id = id_at(unix_ms() - MINUTE);

  let prompt = "Match the hero to this.";

  for event in [
    Event::RunQueued {
      attachments: vec![attachment.clone()],
      id,
      origin: Origin::User,
      prompt: prompt.into(),
      steer: false,
      thread,
    },
    Event::RunStarted {
      id,
      prompt: prompt.into(),
      session,
    },
    Event::RunCompleted {
      id,
      stop_reason: StopReason::EndTurn,
      transcript: vec![message("Matched the spacing and colours.")].into(),
    },
  ] {
    apply(s, &event);
  }

  s.select(Selection::Thread(thread));

  s.attach([attachment]);

  s.composer = TextEdit::new("Keep the spacing from the screenshot.");
}

pub(crate) fn automation_setup(s: &mut State) {
  automations(s);

  let project = s
    .model
    .projects()
    .iter()
    .find(|(_, project)| project.name == "mikage")
    .map(|(id, _)| *id)
    .unwrap();

  let request = Example::Commits.text();

  let (thread, session) =
    thread(s, ThreadId::generate(), project, request, None);

  run(
    s,
    unix_ms(),
    session,
    &AutomationDraft::setup(
      request,
      &s.model.settings().harness(Some(project)),
      &BTreeMap::new(),
    ),
    Some((
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
      vec![
        tool(ToolCallStatus::Completed, "create_automation"),
        message(
          "Done. “Summarise yesterday's commits” runs on weekdays at 9:00 AM \
           server time and posts in this thread. Tell me here to change it; \
           pause or delete it from Scheduled.",
        ),
      ],
    )),
    2 * MINUTE,
    Some(MINUTE),
  );

  s.select(Selection::Thread(thread));
}

pub(crate) fn automation_thread(s: &mut State) {
  automation_setup(s);

  let Selection::Thread(thread) = s.selection else {
    return;
  };

  let now = unix_ms();

  let session = s
    .model
    .sessions()
    .iter()
    .find(|(_, session)| session.thread == thread)
    .map(|(id, _)| *id)
    .unwrap();

  let spec = AutomationSpec {
    config: BTreeMap::new(),
    harness: s.model.sessions()[&session].harness.clone(),
    project: s.model.threads()[&thread].project,
    prompt: "Summarise yesterday's commits on master in a few bullets.".into(),
    schedule: Schedule::Cron {
      expression: "0 9 * * 1-5".parse().unwrap(),
    },
    title: "Summarise yesterday's commits".into(),
  };

  let automation = AutomationId::generate();

  let run = id_at(now - MINUTE);

  let events = [
    Event::AutomationCreated {
      id: automation,
      next: spec.schedule.next(Timestamp::from(now), &Utc),
      spec: spec.clone(),
      thread: Some(thread),
    },
    Event::RunQueued {
      attachments: Vec::new(),
      id: run,
      origin: Origin::Automation { automation },
      prompt: spec.prompt.clone(),
      steer: false,
      thread,
    },
    Event::RunStarted {
      id: run,
      prompt: spec.prompt.clone(),
      session,
    },
    Event::RunCompleted {
      id: run,
      stop_reason: StopReason::EndTurn,
      transcript: vec![message(
        "- Lay the app out for phones and size the site's demo for them\n\
         - Glide transcript folds open and shut\n\
         - Set the app icon once the first frame is ready",
      )]
      .into(),
    },
    Event::AutomationTriggered {
      id: automation,
      next: spec.schedule.next(Timestamp::from(now), &Utc),
      run,
      thread,
    },
  ];

  for event in events {
    apply(s, &event);
  }

  s.timings.insert(
    run,
    Timing {
      ended: Some(now - 30 * 1000),
      started: now - MINUTE,
    },
  );
}

pub(crate) fn automations(s: &mut State) {
  let demo = populate(s);

  let site = s
    .model
    .projects()
    .iter()
    .find(|(_, project)| project.name == "site")
    .map(|(id, _)| *id)
    .unwrap();

  for event in demo::script::automations(demo.project, site, unix_ms()) {
    apply(s, &event);
  }

  s.select(Selection::Automations);
}

pub(crate) fn automations_empty(s: &mut State) {
  populate(s);

  s.select(Selection::Automations);
}

pub(crate) fn automations_picker(s: &mut State) {
  automations(s);

  s.popover = Some(Popover::Picker(Picker::default()));
}

pub(crate) fn commit(s: &mut State) {
  demo(s);
  s.compose_commit(Publish::Commit);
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

pub(crate) fn defaults(s: &mut State) {
  picker(s);
  s.harness = Some("codex".parse().unwrap());
  s.config.insert("model".into(), "gpt-6.2-sol".into());
}

pub(crate) fn delete_confirm(s: &mut State) {
  demo(s);
  s.dialog = s
    .thread()
    .map(|thread| Dialog::Confirm(Confirm::DeleteThread(thread)));
}

pub(crate) fn demo(s: &mut State) {
  let demo = populate(s);
  s.select(Selection::Thread(demo.main));
}

pub(crate) fn diff_error(s: &mut State) {
  inspector(s);

  let thread = s.thread().unwrap();

  s.diff.options.base = Some("origin/main".into());

  s.diff.show(thread, &[]);

  s.diff.error = Some("no common commit between `origin/main` and HEAD".into());
}

fn detached(s: &mut State, scene: fn(&mut State)) {
  s.mode = Mode::Scene;
  scene(s);
}

pub(crate) fn empty(_: &mut State) {}

pub(crate) fn failed(s: &mut State) {
  let demo = populate(s);
  s.select(Selection::Thread(demo.failed));
}

pub(crate) fn find(s: &mut State) {
  demo(s);

  s.find = Some(Find {
    current: None,
    query: TextEdit::new("spring"),
  });

  let hit = s.hits().pop();

  if let Some(find) = &mut s.find {
    find.current = hit.map(|hit| hit.spot);
  }
}

pub(crate) fn fork(s: &mut State) {
  reading(s);

  let project = s.project().unwrap();

  let source = s.thread().unwrap();

  let forked = s.model.runs_of(source).next().unwrap().0;

  let (fork, session) = thread(
    s,
    ThreadId::generate(),
    project,
    "Explain the event log fork",
    None,
  );

  apply(
    s,
    &Event::ThreadForked {
      id: fork,
      run: forked,
    },
  );

  run(
    s,
    unix_ms(),
    session,
    "Now sketch the migration that adds a column to the event table.",
    Some((
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
      vec![message(
        "Add a `Migration::Events` entry that rewrites each stored event, \
         then run `just bless` so the fixture records the new shape.",
      )],
    )),
    2 * MINUTE,
    Some(MINUTE),
  );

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

pub(crate) fn hero(s: &mut State) {
  let demo = populate(s);
  s.select(Selection::Project(demo.project));
}

pub(crate) fn inspector(s: &mut State) {
  demo(s);

  let thread = s.thread().unwrap();

  s.preferences.inspector = Visibility::Shown;

  s.diff.show(
    thread,
    &[
      FileDiff {
        additions: 3,
        deletions: 1,
        patch: "diff --git a/src/sidebar.rs b/src/sidebar.rs\n--- a/src/sidebar.rs\n+++ b/src/sidebar.rs\n@@ -40,7 +40,9 @@ pub fn sidebar(s: &State) -> El {\n   col()\n-    .w(WIDTH)\n+    .split(SplitView::new(\"sidebar\"))\n+    .min_w(MIN)\n+    .max_w(MAX)\n     .children(rows)\n".into(),
        path: "src/sidebar.rs".into(),
        truncated: false,
      },
      FileDiff {
        additions: 4,
        deletions: 0,
        patch: "diff --git a/src/split_view.rs b/src/split_view.rs\nnew file mode 100644\n--- /dev/null\n+++ b/src/split_view.rs\n@@ -0,0 +1,4 @@\n+pub struct SplitView {\n+  key: &'static str,\n+  width: f32,\n+}\n".into(),
        path: "src/split_view.rs".into(),
        truncated: false,
      },
    ],
  );

  s.diff.toggle(0);
}

pub(crate) fn keybindings(s: &mut State) {
  demo(s);
  s.modal = Some(Modal::Settings(Pane::Keybindings));
}

pub(crate) fn launcher(s: &mut State) {
  inspector(s);

  s.diff.tab = Visibility::Hidden;
}

pub(crate) fn loading(s: &mut State) {
  s.connection = Connection::Booting(Boot::Starting);
}

pub(crate) fn machine(s: &mut State) {
  demo(s);

  s.machine = Some(Machine {
    cpu: 100.0,
    disk: Capacity {
      total: 2_000_000_000_000,
      used: 1_912_000_000_000,
    },
    memory: Capacity {
      total: 64 << 30,
      used: 61 << 30,
    },
    ..demo::script::machine()
  });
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

  s.streams.insert(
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

pub(crate) fn no_turns(s: &mut State) {
  inspector(s);

  let thread = s
    .model
    .threads()
    .keys()
    .copied()
    .find(|thread| s.turns(*thread).is_empty())
    .unwrap();

  s.select(Selection::Thread(thread));

  s.preferences.pick(thread, Scope::Latest);

  s.error = None;
}

pub(crate) fn inbox(s: &mut State) {
  demo(s);
  s.select(Selection::Inbox);
}

pub(crate) fn palette(s: &mut State) {
  demo(s);
  s.palette = Some(CommandPalette::default());
}

pub(crate) fn palette_projects(s: &mut State) {
  demo(s);

  s.palette = Some(CommandPalette {
    page: Some(Page::Projects),
    ..CommandPalette::default()
  });
}

pub(crate) fn signed_out(s: &mut State) {
  hero(s);

  probe(
    s,
    mikage_protocol::Settings::HARNESS,
    ProbeStatus::Unauthenticated,
    Some("0.31.4"),
    None,
    None,
    None,
  );
}

pub(crate) fn slash(s: &mut State) {
  demo(s);

  let (thread, session) = s
    .model
    .sessions()
    .iter()
    .map(|(id, session)| (session.thread, *id))
    .find(|(thread, _)| {
      s.model.threads()[thread].title == "Write release notes"
    })
    .unwrap();

  s.model
    .apply(&Event::SessionCommands {
      commands: [
        ("review", "Review the current branch for bugs"),
        ("init", "Write a CLAUDE.md for this repository"),
        (
          "release-notes",
          "Draft release notes from the commits since the last tag",
        ),
        ("compact", "Summarize the conversation to free up context"),
      ]
      .into_iter()
      .map(|(name, description)| SlashCommand {
        description: description.into(),
        hint: None,
        name: name.into(),
      })
      .collect(),
      id: session,
    })
    .unwrap();

  s.select(Selection::Thread(thread));

  s.composer = TextEdit::new("/re");
}

pub(crate) fn paused(s: &mut State) {
  queued(s);

  let thread = s.thread().unwrap();

  let run = s.running(thread).unwrap();

  apply(
    s,
    &Event::RunCompleted {
      id: run,
      stop_reason: StopReason::Cancelled,
      transcript: Transcript::default(),
    },
  );

  apply(s, &Event::QueuePaused { thread });

  s.composer = TextEdit::default();
}

pub(crate) fn permissions(s: &mut State) {
  hero(s);
  s.popover = Some(Popover::Permissions);
}

pub(crate) fn picker(s: &mut State) {
  let demo = populate(s);

  for (harness, models) in [
    (
      "claude-code",
      [
        ("opus", "Claude Opus 5.5"),
        ("sonnet", "Claude Sonnet 5.5"),
        ("fable", "Claude Fable 5.2"),
        ("haiku", "Claude Haiku 5.5"),
        ("opus-5", "Claude Opus 5"),
        ("sonnet-5", "Claude Sonnet 5"),
      ]
      .as_slice(),
    ),
    (
      "codex",
      [
        ("gpt-6.3-astra", "GPT-6.3-Astra"),
        ("gpt-6.2-sol", "GPT-6.2-Sol"),
        ("gpt-6.1-terra", "GPT-6.1 Terra"),
      ]
      .as_slice(),
    ),
  ] {
    let id = SessionId::generate();

    apply(
      s,
      &Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: harness.parse().unwrap(),
        id,
        native: None,
        thread: demo.bench,
      },
    );

    apply(
      s,
      &Event::SessionConfigured {
        id,
        options: vec![
          config("model", Category::Model, "Model", models[0].0, models),
          config(
            "effort",
            Category::ThoughtLevel,
            "Reasoning",
            "high",
            &[
              ("low", "Low"),
              ("medium", "Medium"),
              ("high", "High"),
              ("max", "Max"),
            ],
          ),
          config(
            "mode",
            Category::Mode,
            "Mode",
            "default",
            &[
              ("default", "Always ask"),
              ("acceptEdits", "Accept edits"),
              ("bypassPermissions", "Full access"),
            ],
          ),
          config(
            "speed",
            Category::Speed,
            "Speed",
            "standard",
            &[("standard", "Standard"), ("fast", "Fast")],
          ),
        ],
      },
    );
  }

  s.select(Selection::Project(demo.project));

  s.popover = Some(Popover::Picker(Picker::default()));
}

pub(crate) fn picker_setup(s: &mut State) {
  picker(s);

  probes(s);

  s.popover = Some(Popover::Picker(Picker {
    rail: Rail::Harness("codex".parse().unwrap()),
    ..Picker::default()
  }));
}

pub(crate) fn pull_request(s: &mut State) {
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
        title: "Add a sidebar shortcut".into(),
        url: "https://github.com/example/mikage/pull/128".into(),
      },
      thread,
    },
    Event::WorktreeCommitted {
      commit: "5f0c3e2a9b1d4c6e8f7a0b2c4d6e8f0a1b3c5d7e".into(),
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
      commit: Some("5f0c3e2a9b1d4c6e8f7a0b2c4d6e8f0a1b3c5d7e".into()),
      message: "fatal: unable to access 'https://github.com/example/mikage/': Could not resolve host: github.com".into(),
      thread,
    },
  ] {
    apply(s, &event);
  }
}

pub(crate) fn question(s: &mut State) {
  ask(
    s,
    false,
    [
      ("0", "Any free port"),
      ("7272", "7272"),
      ("reserved", "A reserved port outside the ephemeral range"),
    ]
    .into_iter()
    .map(|(id, name)| ApprovalOption {
      id: id.into(),
      kind: ApprovalOptionKind::Other,
      name: name.into(),
    })
    .collect(),
  );
}

pub(crate) fn question_answered(s: &mut State) {
  question(s);

  let (id, _) = s.question().unwrap();

  apply(
    s,
    &Event::ApprovalResolved {
      id,
      response: ApprovalResponse::Selected {
        option: "7272".into(),
      },
    },
  );
}

pub(crate) fn question_input(s: &mut State) {
  ask(s, true, Vec::new());
}

pub(crate) fn queued(s: &mut State) {
  let demo = populate(s);

  for (index, prompt) in
    ["Also cover the empty log.", "Then write up the numbers."]
      .into_iter()
      .enumerate()
  {
    apply(
      s,
      &Event::RunQueued {
        attachments: Vec::new(),
        id: id_at(unix_ms() - MINUTE + i64::try_from(index).unwrap()),
        origin: Origin::User,
        prompt: prompt.into(),
        steer: false,
        thread: demo.bench,
      },
    );
  }

  s.select(Selection::Thread(demo.bench));

  s.composer = TextEdit::new("Skip the warmup pass.");
}

pub(crate) fn reading(s: &mut State) {
  demo(s);

  let project = s.project().unwrap();

  let (thread, session) = thread(
    s,
    ThreadId::generate(),
    project,
    "Explain the event log",
    None,
  );

  run(
    s,
    unix_ms(),
    session,
    READING_PROMPT,
    Some((
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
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
    )),
    6 * MINUTE,
    Some(5 * MINUTE),
  );

  s.select(Selection::Thread(thread));

  let run = s.model.runs_of(thread).next().unwrap().0;

  s.expanded.insert(format!("run-{run}/plan-0"));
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

  s.streams.insert(run, items.into());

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

pub(crate) fn remove_confirm(s: &mut State) {
  demo(s);
  s.dialog = named(s, "site")
    .map(|project| Dialog::Confirm(Confirm::RemoveProject(project)));
}

pub(crate) fn rewind(s: &mut State) {
  let demo = populate(s);

  s.select(Selection::Thread(demo.failed));

  s.dialog = s
    .model
    .runs_of(demo.failed)
    .next()
    .map(|(id, _)| Dialog::Rewind(id));
}

fn probe(
  s: &mut State,
  harness: &str,
  status: ProbeStatus,
  version: Option<&str>,
  account: Option<&str>,
  support: Option<Support>,
  message: Option<&str>,
) {
  apply(
    s,
    &Event::HarnessProbed {
      harness: harness.parse().unwrap(),
      probe: Probe {
        account: account.map(Into::into),
        auth: vec![
          AuthMethod {
            description: Some("Opens your browser".into()),
            id: "browser".into(),
            kind: AuthKind::Agent,
            name: "Sign in".into(),
          },
          AuthMethod {
            description: None,
            id: "login".into(),
            kind: AuthKind::Terminal {
              command: format!("{harness} login"),
            },
            name: "Log in".into(),
          },
        ],
        message: message.map(Into::into),
        options: demo::script::options(&harness.parse().unwrap()),
        status,
        support,
        version: version.map(Into::into),
      },
    },
  );
}

fn probed(s: &mut State) {
  for harness in ["claude-code", "codex"] {
    let harness = harness.parse::<HarnessName>().unwrap();

    apply(
      s,
      &Event::HarnessProbed {
        probe: Probe {
          account: None,
          auth: Vec::new(),
          message: None,
          options: demo::script::options(&harness),
          status: ProbeStatus::Ready,
          support: None,
          version: None,
        },
        harness,
      },
    );
  }
}

fn probes(s: &mut State) {
  for (harness, status, version, account, support, message) in [
    (
      "antigravity",
      ProbeStatus::Ready,
      Some("1.4.0"),
      None,
      Some(Support::Broken),
      None,
    ),
    (
      "claude-code",
      ProbeStatus::Ready,
      Some("0.31.4"),
      Some("Claude Max"),
      None,
      None,
    ),
    (
      "codex",
      ProbeStatus::Unauthenticated,
      Some("0.14.0"),
      None,
      None,
      None,
    ),
    ("cursor", ProbeStatus::Disabled, None, None, None, None),
    (
      "fx",
      ProbeStatus::Error,
      None,
      None,
      None,
      Some("`fx` did not start within 120 seconds"),
    ),
    (
      "kiro",
      ProbeStatus::Warning,
      Some("2.28.1"),
      None,
      Some(Support::Supported),
      Some("agent returned error for `session/new`: model unavailable"),
    ),
    (
      "opencode",
      ProbeStatus::Checking,
      Some("1.16.2"),
      None,
      None,
      None,
    ),
    (
      "pi",
      ProbeStatus::Missing,
      None,
      None,
      None,
      Some("failed to spawn pi `pi`: No such file or directory (os error 2)"),
    ),
  ] {
    probe(s, harness, status, version, account, support, message);
  }
}

pub(crate) fn provider_add(s: &mut State) {
  providers(s);

  s.add_provider();
}

pub(crate) fn provider_edit(s: &mut State) {
  providers(s);

  let harness = "claude-code".parse::<HarnessName>().unwrap();

  for (key, value) in [
    (
      "harness.claude-code.args",
      SettingValue::from(vec!["--verbose".to_owned()]),
    ),
    (
      "harness.claude-code.env.ANTHROPIC_BASE_URL",
      "https://foo.test".into(),
    ),
    (
      "harness.claude-code.favorites",
      vec!["sonnet".to_owned()].into(),
    ),
    (
      "harness.claude-code.hidden",
      vec!["haiku".to_owned()].into(),
    ),
    (
      "harness.claude-code.secret.ANTHROPIC_API_KEY",
      SettingValue::Bool(true),
    ),
  ] {
    apply(
      s,
      &Event::SettingChanged {
        key: key.parse().unwrap(),
        scope: mikage_protocol::Scope::Global,
        value: Some(value),
      },
    );
  }

  s.list_harnesses();

  s.select_provider(harness.clone());

  s.edit_instance(&harness).program = TextEdit::new("/opt/claude/bin/claude");
}

pub(crate) fn providers(s: &mut State) {
  demo(s);

  probes(s);

  s.checked = Some(unix_ms() - 3 * MINUTE);

  apply(
    s,
    &Event::SettingChanged {
      key: "harness.cursor.enabled".parse().unwrap(),
      scope: mikage_protocol::Scope::Global,
      value: Some(SettingValue::Bool(false)),
    },
  );

  s.list_harnesses();

  s.modal = Some(Modal::Settings(Pane::Providers));
}

pub(crate) fn settings(s: &mut State) {
  demo(s);
  s.modal = Some(Modal::Settings(Pane::Appearance));
}

pub(crate) fn settled(s: &mut State) {
  sidebar(s);

  for title in ["Tidy error types", "Migrate blog to markdown"] {
    let id = s
      .model
      .threads()
      .iter()
      .find(|(_, thread)| thread.title == title)
      .map(|(id, _)| *id)
      .unwrap();

    let sessions = s
      .model
      .sessions()
      .iter()
      .filter(|(_, session)| {
        session.thread == id && session.state == SessionState::Running
      })
      .map(|(session, _)| *session)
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
  s.sheet = Visibility::Shown;
}

pub(crate) fn sidebar(s: &mut State) {
  demo(s);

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
      id: ThreadId::generate(),
      parent: None,
      pending: false,
      project: scratch,
      title: "Sketch a pricing page".into(),
      worktree: "/data/scratch".into(),
    },
  );

  let titled = |s: &State, title: &str| {
    s.model
      .threads()
      .iter()
      .find(|(_, thread)| thread.title == title)
      .map(|(id, thread)| (*id, thread.project))
      .unwrap()
  };

  let (flaky, _) = titled(s, "Fix flaky reconnect test");

  apply(s, &Event::ThreadPinned { id: flaky });

  let (_, site) = titled(s, "Fix og images");

  s.fold(site);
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
  demo(s);

  let (tidy, project) = s
    .model
    .threads()
    .iter()
    .find(|(_, thread)| thread.title == "Tidy error types")
    .map(|(id, thread)| (*id, thread.project))
    .unwrap();

  let (open, settled) = (ThreadId::generate(), ThreadId::generate());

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

pub(crate) fn threads(s: &mut State) {
  picker(s);

  s.popover = None;

  let project = s.projects()[0];

  let option = |option: &str| SettingKey::Option {
    harness: "codex".parse().unwrap(),
    option: option.into(),
  };

  for (project, key, value) in [
    (None, SettingKey::Harness, "codex"),
    (None, option("model"), "gpt-6.2-sol"),
    (Some(project), option("effort"), "max"),
  ] {
    apply(
      s,
      &Event::SettingChanged {
        key,
        scope: project.into(),
        value: Some(value.into()),
      },
    );
  }

  s.settings_project = Some(project);

  s.modal = Some(Modal::Settings(Pane::Threads));
}

pub(crate) fn stress(s: &mut State) {
  stress_thread(s);
}

pub(crate) fn stress_approval(s: &mut State) {
  let session = stress_thread(s);

  apply(
    s,
    &Event::ApprovalRequested {
      detail: ToolDetail {
        input: Some(json!({"command": STRESS_COMMAND.repeat(4)}).to_string()),
        kind: ToolKind::Execute,
        ..ToolDetail::default()
      },
      id: ApprovalId::generate(),
      input: false,
      options: vec![
        ApprovalOption {
          id: "allow".into(),
          kind: ApprovalOptionKind::AllowOnce,
          name: "Allow once".into(),
        },
        ApprovalOption {
          id: "always".into(),
          kind: ApprovalOptionKind::AllowAlways,
          name: format!("Always allow {STRESS_WORD}"),
        },
        ApprovalOption {
          id: "reject".into(),
          kind: ApprovalOptionKind::RejectOnce,
          name: "Reject".into(),
        },
      ],
      session,
      title: STRESS_COMMAND.repeat(4),
    },
  );
}

fn stress_thread(s: &mut State) -> SessionId {
  let demo = populate(s);

  let now = unix_ms();

  s.harnesses.push(HarnessInfo {
    label: "An Extremely Long Harness Label That Keeps Going".into(),
    ..HarnessInfo::local("kiro".parse().unwrap())
  });

  let projects = [
    "a-remarkably-long-project-name-for-a-monorepo-with-many-packages",
    "日本語のプロジェクト 🚀",
    "مشروع طويل",
  ]
  .into_iter()
  .map(|name| {
    let id = ProjectId::generate();

    apply(
      s,
      &Event::ProjectCreated {
        id,
        name: name.into(),
        root: format!("/src/{name}").into(),
      },
    );

    id
  })
  .collect::<Vec<ProjectId>>();

  let stressed = |s: &mut State, index: usize, project, parent| {
    let thread = ThreadId::generate_at(
      (now - 1000 - i64::try_from(index).unwrap()).unsigned_abs(),
    );

    let session = SessionId::generate();

    let title = STRESS_TITLES[index % STRESS_TITLES.len()];

    for event in [
      Event::ThreadCreated {
        id: thread,
        parent,
        pending: true,
        project,
        title: title.into(),
        worktree: format!("/data/worktrees/{STRESS_WORD}-{index}").into(),
      },
      Event::WorktreeAdded {
        base: Some(format!("origin/{STRESS_WORD}")),
        branch: Some(format!("mikage/feature/{STRESS_WORD}-{index}")),
        remote: Some("origin".into()),
        thread,
      },
      Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness: mikage_protocol::Settings::HARNESS.parse().unwrap(),
        id: session,
        native: None,
        thread,
      },
    ] {
      apply(s, &event);
    }

    (thread, session)
  };

  for index in 0..40 {
    let project = if index % 4 == 0 {
      demo.project
    } else {
      projects[index % projects.len()]
    };

    let (thread, session) = stressed(s, index, project, None);

    match index % 5 {
      0 => run(
        s,
        now,
        session,
        STRESS_TITLES[index % STRESS_TITLES.len()],
        None,
        MINUTE,
        None,
      ),
      1 => run(
        s,
        now,
        session,
        STRESS_WORD,
        Some((
          RunState::Failed {
            message: format!("harness exited with status 101: {STRESS_PATH}"),
          },
          Vec::new(),
        )),
        3 * MINUTE,
        Some(2 * MINUTE),
      ),
      _ => {}
    }

    match index {
      3 | 7 => apply(s, &Event::ThreadPinned { id: thread }),
      5 => apply(
        s,
        &Event::ThreadSnoozed {
          id: thread,
          until: Timestamp::from(now + 400 * 24 * 60 * MINUTE),
        },
      ),
      9 | 11 | 13 | 16 => apply(s, &Event::ThreadArchived { id: thread }),
      _ => {}
    }
  }

  let (main, session) = stressed(s, 40, demo.project, None);

  apply(
    s,
    &Event::SessionConfigured {
      id: session,
      options: vec![config(
        "model",
        Category::Model,
        "Model",
        "long",
        &[
          (
            "long",
            "An Extraordinarily Long Model Name 5.5 (1M context, preview)",
          ),
          ("short", "M"),
        ],
      )],
    },
  );

  let titles = [
    "Run cargo test --workspace \\\n  --features foo,bar \\\n  -- --nocapture",
    &format!("Read {STRESS_PATH}"),
    STRESS_COMMAND,
    "grep -rn \"🚀\" 日本語/ディレクトリ/ファイル",
    "",
    STRESS_WORD,
    "Edit crates/mikage-ui/src/component/sidebar.rs",
    "إصلاح الملف",
  ];

  let mut items = (0..200)
    .map(|index| {
      let status = if index % 37 == 5 {
        ToolCallStatus::Failed
      } else {
        ToolCallStatus::Completed
      };

      tool_call(
        ToolKind::Execute,
        status,
        titles[index % titles.len()],
        &json!({"command": titles[index % titles.len()]}),
        &format!("{STRESS_WORD}\n{}", STRESS_TITLES[1]),
      )
    })
    .collect::<Vec<Item>>();

  items.insert(40, message(STRESS_MARKDOWN));

  items.insert(80, thought(&STRESS_WORD.repeat(4)));

  items.insert(
    120,
    Item::ToolCall {
      detail: ToolDetail {
        content: vec![ToolContent::Diff {
          new: format!(
            "{}\n{STRESS_WORD}\n",
            STRESS_MARKDOWN.replace('|', "+")
          ),
          old: Some(STRESS_MARKDOWN.into()),
          path: STRESS_PATH.into(),
        }],
        kind: ToolKind::Edit,
        ..ToolDetail::default()
      },
      id: "edit".into(),
      status: ToolCallStatus::Completed,
      title: format!("Edit {STRESS_PATH}"),
    },
  );

  items.push(message(STRESS_MARKDOWN));

  run(
    s,
    now,
    session,
    &format!(
      "{}\n\n{STRESS_WORD}\n{}",
      STRESS_TITLES[1], STRESS_TITLES[7]
    ),
    Some((
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
      items,
    )),
    90 * MINUTE,
    Some(30 * MINUTE),
  );

  run(
    s,
    now,
    session,
    "",
    Some((
      RunState::Failed {
        message: format!(
          "harness exited with status 1:\n{STRESS_PATH}\n{}",
          STRESS_TITLES[7].repeat(3)
        ),
      },
      vec![tool(ToolCallStatus::Failed, STRESS_TITLES[1])],
    )),
    20 * MINUTE,
    Some(19 * MINUTE),
  );

  run(s, now, session, STRESS_TITLES[4], None, 5 * MINUTE, None);

  let live = running(s, session);

  s.streams.insert(
    live,
    vec![
      Item::Plan {
        entries: STRESS_TITLES
          .iter()
          .enumerate()
          .map(|(index, content)| PlanEntry {
            content: (*content).into(),
            status: match index % 3 {
              0 => PlanStatus::Completed,
              1 => PlanStatus::InProgress,
              _ => PlanStatus::Pending,
            },
          })
          .collect(),
      },
      tool_call(
        ToolKind::Execute,
        ToolCallStatus::InProgress,
        titles[0],
        &json!({"command": titles[0]}),
        &STRESS_TITLES[1].repeat(20),
      ),
    ]
    .into(),
  );

  for (index, (child, child_session)) in (0..30)
    .map(|index| stressed(s, 50 + index, demo.project, Some(main)))
    .collect::<Vec<(ThreadId, SessionId)>>()
    .into_iter()
    .enumerate()
  {
    run(
      s,
      now,
      child_session,
      STRESS_TITLES[index % STRESS_TITLES.len()],
      None,
      4 * MINUTE,
      None,
    );

    let task = TaskId::generate();

    apply(
      s,
      &Event::TaskCreated {
        child,
        id: task,
        parent: main,
        parent_run: Some(live),
        run: running(s, child_session),
        title: STRESS_TITLES[index % STRESS_TITLES.len()].into(),
      },
    );

    if index % 3 == 0 {
      apply(
        s,
        &Event::TaskEnded {
          id: task,
          state: TaskOutcome::Failed {
            message: STRESS_TITLES[7].repeat(2),
          },
          wake: None,
        },
      );
    }
  }

  for index in 0..8 {
    apply(
      s,
      &Event::RunQueued {
        attachments: Vec::new(),
        id: id_at(now - MINUTE + index),
        origin: Origin::User,
        prompt: STRESS_TITLES[usize::try_from(index).unwrap()].into(),
        steer: false,
        thread: main,
      },
    );
  }

  apply(
    s,
    &Event::WorktreeChanged {
      files: (0..1000)
        .map(|index| FileChange {
          additions: 12345,
          deletions: 9876,
          path: format!("{}/{index}.rs", &STRESS_PATH[1..]),
        })
        .collect(),
      thread: main,
      uncommitted: true,
    },
  );

  apply(
    s,
    &Event::PullRequestOpened {
      pull_request: PullRequest {
        number: 123_456,
        title: STRESS_TITLES[7].into(),
        url: format!("https://github.com/example/mikage/pull/{STRESS_WORD}"),
      },
      thread: main,
    },
  );

  for (index, title) in STRESS_TITLES
    .iter()
    .filter(|title| !title.is_empty())
    .enumerate()
  {
    let spec = AutomationSpec {
      config: BTreeMap::new(),
      harness: mikage_protocol::Settings::HARNESS.parse().unwrap(),
      project: projects[index % projects.len()],
      prompt: format!(
        "{STRESS_WORD} {}",
        STRESS_TITLES[(index + 1) % STRESS_TITLES.len()]
      ),
      schedule: if index % 2 == 0 {
        Schedule::Interval {
          minutes: NonZeroU32::new(u32::try_from(index + 1).unwrap() * 997)
            .unwrap(),
        }
      } else {
        Schedule::Cron {
          expression: "15,45 1-23/2 1,15 1-11 1-5".parse().unwrap(),
        }
      },
      title: (*title).into(),
    };

    let id = AutomationId::generate();

    apply(
      s,
      &Event::AutomationCreated {
        id,
        next: spec.schedule.next(Timestamp::from(now), &Utc),
        spec,
        thread: None,
      },
    );

    if index % 3 == 0 {
      apply(
        s,
        &Event::AutomationSkipped {
          id,
          next: None,
          reason: STRESS_TITLES[7].repeat(2),
        },
      );
    }
  }

  s.select(Selection::Thread(main));

  s.attach((0..20).map(|index| {
    format!(
      "{STRESS_PATH}{index}.{}",
      if index % 2 == 0 { "png" } else { "rs" }
    )
    .parse()
    .unwrap()
  }));

  s.composer = TextEdit::new(format!(
    "{}\n{STRESS_WORD}\n{}",
    STRESS_TITLES[1], STRESS_TITLES[4]
  ));

  s.error = Some(format!("{STRESS_WORD}: {}", STRESS_TITLES[7]));

  session
}

pub(crate) fn thinking(s: &mut State) {
  let demo = populate(s);
  s.select(Selection::Thread(demo.bench));
}

pub(crate) fn tasks(s: &mut State) {
  let demo = populate(s);

  let now = unix_ms();

  let (parent, session) = thread(
    s,
    ThreadId::generate_at((now - 8 * MINUTE).unsigned_abs()),
    demo.project,
    "Speed up replay",
    None,
  );

  run(
    s,
    now,
    session,
    "Split the replay work across agents, one per bottleneck.",
    Some((
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
      vec![message(
        "Started five tasks, one per bottleneck. I'll pick up each result \
         as it lands.",
      )],
    )),
    8 * MINUTE,
    Some(7 * MINUTE + 40 * SECOND),
  );

  let last = |s: &State, thread: ThreadId| s.model.last_run(thread).unwrap().0;

  let parent_run = last(s, parent);

  let completed =
    |stop_reason, items| Some((RunState::Completed { stop_reason }, items));

  let failed = |message: &str, items| {
    Some((
      RunState::Failed {
        message: message.into(),
      },
      items,
    ))
  };

  let children = [
    (
      "Profile replay allocations",
      "claude-code",
      None,
      None,
      7 * MINUTE + 30 * SECOND,
      None,
    ),
    (
      "Benchmark the redb flush",
      "codex",
      None,
      None,
      7 * MINUTE + 20 * SECOND,
      None,
    ),
    (
      "Drop the state clone per commit",
      "claude-code",
      completed(
        StopReason::EndTurn,
        vec![message(
          "`Store::commit` now applies each event to the live state in \
           place and only clones on rollback. Replaying 10k events drops \
           from 412 ms to 96 ms.",
        )],
      ),
      Some(TaskOutcome::Completed {
        result: "`Store::commit` now applies each event to the live state \
                 in place and only clones on rollback. Replaying 10k events \
                 drops from 412 ms to 96 ms."
          .into(),
      }),
      7 * MINUTE + 10 * SECOND,
      Some(3 * MINUTE),
    ),
    (
      "Port the fixtures to v3",
      "codex",
      failed("3 fixtures no longer parse", Vec::new()),
      Some(TaskOutcome::Failed {
        message: "3 fixtures no longer parse".into(),
      }),
      7 * MINUTE,
      Some(5 * MINUTE + 48 * SECOND),
    ),
    (
      "Rewrite the snapshot format",
      "codex",
      completed(StopReason::Cancelled, Vec::new()),
      Some(TaskOutcome::Cancelled),
      6 * MINUTE + 50 * SECOND,
      Some(6 * MINUTE + 9 * SECOND),
    ),
  ];

  let mut ids = Vec::new();

  for (title, harness, end, state, started, ended) in children {
    let (child, session) = thread_on(
      s,
      ThreadId::generate(),
      demo.project,
      title,
      Some(parent),
      harness.parse().unwrap(),
    );

    run(s, now, session, title, end, started, ended);

    let id = TaskId::generate();

    apply(
      s,
      &Event::TaskCreated {
        child,
        id,
        parent,
        parent_run: Some(parent_run),
        run: last(s, child),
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

    ids.push((id, child, session));
  }

  let (_, working, _) = ids[0];

  s.streams.insert(
    last(s, working),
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

  let wake = id_at(now - 3 * MINUTE);

  apply(
    s,
    &Event::RunQueued {
      attachments: Vec::new(),
      id: wake,
      origin: Origin::Task { task: done },
      prompt: "Task finished.".into(),
      steer: false,
      thread: parent,
    },
  );

  apply(
    s,
    &Event::RunStarted {
      id: wake,
      prompt: "Task finished.".into(),
      session,
    },
  );

  apply(
    s,
    &Event::RunCompleted {
      id: wake,
      stop_reason: StopReason::EndTurn,
      transcript: vec![message(
        "That removes the biggest cost. Waiting on the profile before \
         touching the flush path.",
      )]
      .into(),
    },
  );

  s.timings.insert(
    wake,
    Timing {
      ended: Some(now - 2 * MINUTE - 40 * SECOND),
      started: now - 3 * MINUTE,
    },
  );

  s.select(Selection::Thread(parent));
}

pub(crate) fn terminal(s: &mut State) {
  demo(s);

  s.mode = Mode::Scene;

  let id = s.toggle_terminal().unwrap();

  let thread = s.thread().unwrap();

  let prompt = format!(
    "{} % ",
    s.model.threads()[&thread].worktree.file_name().unwrap()
  );

  s.drawers
    .get_mut(&thread)
    .unwrap()
    .terminal_mut(id)
    .unwrap()
    .feed(&format!(
      "cargo test -p mikage-ui\r\n\
       \x1b[1;32m   Compiling\x1b[0m mikage-ui v0.1.0\r\n\
       \x1b[1;32m    Finished\x1b[0m `test` profile [unoptimized + debuginfo] \
       target(s) in 4.21s\r\n\
       \x1b[1;32m     Running\x1b[0m unittests src/lib.rs\r\n\r\n\
       running 128 tests\r\n\
       test result: \x1b[32mok\x1b[0m. 128 passed; 0 failed; 0 ignored\r\n\r\n\
       {prompt}git status --short\r\n\
       \x1b[31m M\x1b[0m src/reconnect.rs\r\n\
       \x1b[31m M\x1b[0m tests/reconnect.rs\r\n\
       {prompt}"
    ));
}

pub(crate) fn terminal_close(s: &mut State) {
  terminal(s);

  s.dialog = s
    .drawer()
    .map(|drawer| Dialog::Confirm(Confirm::CloseTerminal(drawer.active)));
}

pub(crate) fn terminal_scrollback(s: &mut State) {
  demo(s);

  s.mode = Mode::Scene;

  let id = s.toggle_terminal().unwrap();

  let thread = s.thread().unwrap();

  let prompt = format!(
    "{} % ",
    s.model.threads()[&thread].worktree.file_name().unwrap()
  );

  let earlier = [
    "cargo build".into(),
    "   Compiling mikage-ui v0.1.0".into(),
    "error[E0599]: no method named `rank` found for enum `Status`".into(),
    "   --> crates/mikage-ui/src/component/sidebar.rs:121:39".into(),
    "    |".into(),
    "121 |   rows.sort_by_key(|row| (row.status.rank(), Reverse(row.id)));"
      .into(),
    "    |                                       ^^^^ method not found".into(),
    String::new(),
    "error: could not compile `mikage-ui` (lib) due to 1 previous error".into(),
    format!("{prompt}npm run dev --prefix www"),
    String::new(),
    "  VITE v6.0.3  ready in 412 ms".into(),
    String::new(),
    "  ➜  Local:   http://localhost:5173/".into(),
    "  ➜  Network: use --host to expose".into(),
  ];

  let later = (1..=24)
    .map(|n| format!("  [vite] hmr update /src/App.tsx (x{n})"))
    .collect::<Vec<String>>();

  let local = earlier
    .iter()
    .position(|line| line.contains("Local:"))
    .unwrap();

  let error = earlier
    .iter()
    .position(|line| line.starts_with("error[E0599]"))
    .unwrap();

  let link = Hyperlink::detect(&earlier[local])
    .into_iter()
    .next()
    .unwrap();

  let terminal = s
    .drawers
    .get_mut(&thread)
    .unwrap()
    .terminal_mut(id)
    .unwrap();

  terminal.resize([1200.0, Drawer::HEIGHT - 1.0], Terminal::CELL_WIDTH);

  terminal.feed(&format!("{}\r\n", earlier.join("\r\n")));

  terminal.feed(&format!("{}\r\n", later[..12].join("\r\n")));

  terminal.scroll(Terminal::CELL_HEIGHT * 14.0);

  terminal.feed(&format!("{}\r\n{prompt}", later[12..].join("\r\n")));

  terminal.selection = Some(Region {
    anchor: Point {
      col: 0,
      line: error,
    },
    head: Point {
      col: 56,
      line: error + 1,
    },
  });

  terminal.link = Some(TerminalLink {
    hyperlink: link,
    line: local,
  });
}

pub(crate) fn terminal_split(s: &mut State) {
  terminal(s);

  s.open_terminal(Some(Split::SideBySide)).unwrap();
}

fn config(
  id: &str,
  category: Category,
  name: &str,
  current: &str,
  values: &[(&str, &str)],
) -> ConfigOption {
  ConfigOption {
    category: Some(category),
    current: current.into(),
    id: id.into(),
    name: name.into(),
    values: values
      .iter()
      .map(|(value, name)| ConfigValue {
        name: (*name).into(),
        value: (*value).into(),
      })
      .collect(),
  }
}

fn apply(s: &mut State, event: &Event) {
  s.model.apply(event).unwrap();
}

fn id_at(at: i64) -> RunId {
  RunId::generate_at(at.unsigned_abs())
}

pub(crate) fn jobs(s: &mut State) {
  woken(s);

  let now = unix_ms();

  let id = s
    .model
    .sessions()
    .iter()
    .find(|(_, session)| Some(session.thread) == s.thread())
    .map(|(id, _)| *id)
    .unwrap();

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

fn message(text: &str) -> Item {
  Item::Message { text: text.into() }
}

fn named(s: &State, name: &str) -> Option<ProjectId> {
  s.model
    .projects()
    .iter()
    .find(|(_, project)| project.name == name)
    .map(|(id, _)| *id)
}

fn populate(s: &mut State) -> Demo {
  let now = unix_ms();

  s.machine = Some(demo::script::machine());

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

  run(
    s,
    now,
    profile_session,
    "Profile allocations during log replay and report the top three sites.",
    Some((
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
      vec![message("Most allocations come from cloning transcripts.")],
    )),
    20 * MINUTE,
    Some(14 * MINUTE),
  );

  run(
    s,
    now,
    tidy_session,
    "Collapse the error variants that only wrap io::Error.",
    Some((
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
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
    )),
    125 * MINUTE,
    Some(122 * MINUTE),
  );

  run(
    s,
    now,
    blog_session,
    "Move the blog posts from HTML to markdown.",
    Some((
      RunState::Completed {
        stop_reason: StopReason::Cancelled,
      },
      vec![
        thought("There are 41 posts, most with inline styles."),
        tool(ToolCallStatus::Completed, "Read posts/index.html"),
        tool(ToolCallStatus::Completed, "Edit posts/first.md"),
      ],
    )),
    9 * MINUTE,
    Some(3 * MINUTE),
  );

  run(
    s,
    now,
    og_session,
    "The og images render blank on Safari. Fix them.",
    Some((
      RunState::Failed {
        message: "harness exited with status 1: could not find Cargo.toml \
                  in /src/site"
          .into(),
      },
      vec![tool(ToolCallStatus::Failed, "Run cargo build")],
    )),
    25 * MINUTE,
    Some(25 * MINUTE - 12 * SECOND),
  );

  run(
    s,
    now,
    notes_session,
    "Write release notes for 0.1.",
    Some((
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
      vec![
        tool(
          ToolCallStatus::Completed,
          "Run git log --oneline v0.0.9..HEAD",
        ),
        message("Drafted NOTES.md with 12 changes grouped by crate."),
      ],
    )),
    14 * MINUTE,
    Some(12 * MINUTE),
  );

  run(
    s,
    now,
    bench_session,
    "Benchmark replaying a 50k event log.",
    None,
    48 * SECOND,
    None,
  );

  run(
    s,
    now,
    reconnect_session,
    "The reconnect test is flaky on CI. Make it deterministic.",
    None,
    61 * SECOND,
    None,
  );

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
      options: vec![
        ApprovalOption {
          id: "allow".into(),
          kind: ApprovalOptionKind::AllowOnce,
          name: "Allow once".into(),
        },
        ApprovalOption {
          id: "always".into(),
          kind: ApprovalOptionKind::AllowAlways,
          name: "Always allow".into(),
        },
        ApprovalOption {
          id: "reject".into(),
          kind: ApprovalOptionKind::RejectOnce,
          name: "Reject".into(),
        },
      ],
      session: reconnect_session,
      title: "Run cargo test -p mikage-server --test reconnect".into(),
    },
  );

  run(
    s,
    now,
    sidebar_session,
    "Port the sidebar to SplitView and draw thread status with our own \
     glyphs.",
    Some((
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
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
          "Done. [sidebar.rs](crates/mikage-ui/src/sidebar.rs) is a `SplitView` now, and rows draw their \
           status through `RowStatus::Other`, so the glyphs match the rest \
           of the app.\n\n```rust\nSplitView::new(main)\n  \
           .sidebar(&s.sidebar, |s| &mut s.sidebar, sidebar(s, &k))\n  \
           .build(&k)\n```\n\nThe pane springs open on `GLIDE` and keeps \
           its width between launches.",
        ),
      ],
    )),
    10 * MINUTE,
    Some(7 * MINUTE - 5 * SECOND),
  );

  run(
    s,
    now,
    sidebar_session,
    "Now make rows re-sort when a thread starts waiting, with a spring.",
    None,
    4 * MINUTE + 12 * SECOND,
    None,
  );

  s.streams.insert(
    running(s, reconnect_session),
    vec![
      thought("The test sleeps 100ms and hopes the listener is bound."),
      tool(
        ToolCallStatus::Completed,
        "Read crates/mikage-server/tests/reconnect.rs",
      ),
      tool(
        ToolCallStatus::Completed,
        "Edit crates/mikage-server/tests/reconnect.rs",
      ),
    ]
    .into(),
  );

  s.streams.insert(
    running(s, bench_session),
    vec![thought("A 50k log should replay in well under a second.")].into(),
  );

  s.streams.insert(
    running(s, sidebar_session),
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

  let profile_run = s.model.runs_of(profile).next().map(|(id, _)| id).unwrap();

  let task = TaskId::generate();

  apply(
    s,
    &Event::TaskCreated {
      child: profile,
      id: task,
      parent: bench,
      parent_run: Some(running(s, bench_session)),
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

  s.asked
    .extend(asked.into_iter().map(|id| (id, now - 34 * SECOND)));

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
  }
}

fn run(
  s: &mut State,
  now: i64,
  session: SessionId,
  prompt: &str,
  end: Option<(RunState, Vec<Item>)>,
  started: i64,
  ended: Option<i64>,
) {
  let id = id_at(now - started);

  let thread = s.model.sessions()[&session].thread;

  apply(
    s,
    &Event::RunQueued {
      attachments: Vec::new(),
      id,
      origin: Origin::User,
      prompt: prompt.into(),
      steer: false,
      thread,
    },
  );

  apply(
    s,
    &Event::RunCheckpointed {
      checkpoint: id.to_string(),
      id,
    },
  );

  apply(
    s,
    &Event::RunStarted {
      id,
      prompt: prompt.into(),
      session,
    },
  );

  if let Some((RunState::Completed { .. } | RunState::Failed { .. }, items)) =
    &end
  {
    let content = items
      .iter()
      .flat_map(|item| match item {
        Item::ToolCall { detail, .. } => detail.content.clone(),
        Item::Message { .. } | Item::Plan { .. } | Item::Thought { .. } => {
          Vec::new()
        }
      })
      .collect::<Vec<ToolContent>>();

    let files = Change::files(&content, &s.model.threads()[&thread].worktree)
      .iter()
      .map(FileDiff::change)
      .collect();

    apply(
      s,
      &Event::RunDiffed {
        checkpoint: format!("{id}-end"),
        files,
        id,
      },
    );
  }

  match end {
    Some((RunState::Completed { stop_reason }, items)) => apply(
      s,
      &Event::RunCompleted {
        id,
        stop_reason,
        transcript: items.into(),
      },
    ),
    Some((RunState::Failed { message }, items)) => apply(
      s,
      &Event::RunFailed {
        id,
        message,
        transcript: items.into(),
      },
    ),
    Some((RunState::Cancelled | RunState::Queued | RunState::Running, _))
    | None => {}
  }

  s.timings.insert(
    id,
    Timing {
      ended: ended.map(|ended| now - ended),
      started: now - started,
    },
  );
}

fn running(s: &State, session: SessionId) -> RunId {
  s.model.session_run(session).map(|(id, _)| id).unwrap()
}

fn thought(text: &str) -> Item {
  Item::Thought { text: text.into() }
}

fn thread(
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

fn thread_on(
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

  apply(
    s,
    &Event::WorktreeAdded {
      base: Some("main".into()),
      branch: Some(format!("mikage/{thread}")),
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
      thread,
    },
  );

  (thread, session)
}

fn tool_call(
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

pub(crate) fn tools(s: &mut State) {
  demo(s);

  let thread = s.thread().unwrap();

  let run = s.model.running(thread).map(|(id, _)| id).unwrap();

  s.streams.insert(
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

pub(crate) fn triage(s: &mut State) {
  sidebar(s);

  let titled = |s: &State, title: &str| {
    s.model
      .threads()
      .iter()
      .find(|(_, thread)| thread.title == title)
      .map(|(id, _)| *id)
      .unwrap()
  };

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

  s.undo = Some((
    Undo::Snoozed {
      previous: None,
      thread: titled(s, "Tidy error types"),
    },
    now,
  ));
}

pub(crate) fn tool_diff(s: &mut State) {
  readme(s);

  let (run, index) = s
    .expanded
    .iter()
    .find_map(|key| {
      let (run, index) = key.strip_prefix("run-")?.split_once("/change-")?;
      Some((run.parse::<RunId>().ok()?, index.parse::<usize>().ok()?))
    })
    .unwrap();

  s.open_diff(Scope::Tool { index, run }, None);
}

fn tool(status: ToolCallStatus, title: &str) -> Item {
  Item::ToolCall {
    detail: ToolDetail::default(),
    id: title.into(),
    status,
    title: title.into(),
  }
}

pub(crate) fn turn(s: &mut State) {
  inspector(s);

  let thread = s.thread().unwrap();

  s.preferences.pick(thread, Scope::Latest);
}

pub(crate) fn usage(s: &mut State) {
  let demo = populate(s);

  for event in demo::script::history(demo.project, unix_ms()) {
    apply(s, &event);
  }

  s.select(Selection::Thread(demo.main));

  s.modal = Some(Modal::Usage(UsageView {
    limits: Visibility::Hidden,
    ..UsageView::default()
  }));
}

pub(crate) fn usage_empty(s: &mut State) {
  demo(s);

  s.modal = Some(Modal::Usage(UsageView {
    limits: Visibility::Hidden,
    ..UsageView::default()
  }));
}

pub(crate) fn usage_limits(s: &mut State) {
  usage(s);

  s.modal = Some(Modal::Usage(UsageView::default()));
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

pub(crate) fn woken(s: &mut State) {
  demo(s);

  let (thread, session) = s
    .model
    .sessions()
    .iter()
    .map(|(id, session)| (session.thread, *id))
    .find(|(thread, _)| {
      s.model.threads()[thread].title == "Write release notes"
    })
    .unwrap();

  s.select(Selection::Thread(thread));

  let now = unix_ms();

  run(
    s,
    now,
    session,
    "Run the full test suite in the background. When it finishes, add the \
    result to the notes.",
    Some((
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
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
    )),
    9 * MINUTE,
    Some(8 * MINUTE),
  );

  let id = id_at(now - 4 * MINUTE);

  let notice =
    "Background command \"Run the full test suite\" completed (exit code 0)";

  for event in [
    Event::RunQueued {
      attachments: Vec::new(),
      id,
      origin: Origin::Harness,
      prompt: notice.into(),
      steer: false,
      thread,
    },
    Event::RunStarted {
      id,
      prompt: notice.into(),
      session,
    },
    Event::RunCompleted {
      id,
      stop_reason: StopReason::EndTurn,
      transcript: vec![
        tool(ToolCallStatus::Completed, "Edit NOTES.md"),
        message(
          "The suite passed: 492 tests, none skipped. I added the result to \
          NOTES.md.",
        ),
      ]
      .into(),
    },
  ] {
    apply(s, &event);
  }

  s.timings.insert(
    id,
    Timing {
      ended: Some(now - 3 * MINUTE),
      started: now - 4 * MINUTE,
    },
  );
}

pub(crate) fn worklog(s: &mut State) {
  demo(s);

  let (thread, session) = s
    .model
    .sessions()
    .iter()
    .map(|(id, session)| (session.thread, *id))
    .find(|(thread, _)| {
      s.model.threads()[thread].title == "Write release notes"
    })
    .unwrap();

  s.select(Selection::Thread(thread));

  let now = unix_ms();

  run(
    s,
    now,
    session,
    "Link the notes from the README, then check every link.",
    Some((
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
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
    )),
    3 * MINUTE,
    Some(2 * MINUTE),
  );

  let run = s
    .model
    .runs_of(thread)
    .next_back()
    .map(|(id, _)| id)
    .unwrap();

  s.expanded.insert(format!("run-{run}/fold"));

  s.expanded.insert(format!("run-{run}/group-0"));
}

pub(crate) fn worktrees(s: &mut State) {
  demo(s);

  for (key, value) in [
    (SettingKey::DeleteMerged, SettingValue::Bool(true)),
    (SettingKey::DeleteInactive, SettingValue::Integer(14)),
  ] {
    apply(
      s,
      &Event::SettingChanged {
        key,
        scope: mikage_protocol::Scope::Global,
        value: Some(value),
      },
    );
  }

  let id = CleanupId::generate();

  let threads = [
    ThreadId::generate(),
    ThreadId::generate(),
    ThreadId::generate(),
  ];

  apply(
    s,
    &Event::CleanupStarted {
      entries: Vec::new(),
      id,
      threads: threads.to_vec(),
    },
  );

  for (thread, outcome) in threads.into_iter().zip([
    CleanupOutcome::Removed {
      bytes: 1_840_000_000,
    },
    CleanupOutcome::Removed { bytes: 412_000_000 },
    CleanupOutcome::Kept {
      reason: "has local changes".into(),
    },
  ]) {
    apply(
      s,
      &Event::WorktreeCleaned {
        cleanup: id,
        entry: CleanupEntry {
          outcome,
          path: format!("/worktrees/{thread}").into(),
          thread,
        },
      },
    );
  }

  s.modal = Some(Modal::Settings(Pane::Worktrees));
}
