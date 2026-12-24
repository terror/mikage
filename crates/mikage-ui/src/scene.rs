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
  ("about", |s| detached(s, about)),
  ("about-command", |s| detached(s, about_command)),
  ("about-downloading", |s| detached(s, about_downloading)),
  ("about-ready", |s| detached(s, about_ready)),
  ("about-refused", |s| detached(s, about_refused)),
  ("about-restart", |s| detached(s, about_restart)),
  ("about-update", |s| detached(s, about_update)),
  ("add-project", |s| detached(s, add_project)),
  ("approval", |s| detached(s, approval)),
  ("archive", |s| detached(s, archive)),
  ("attachments", |s| detached(s, attachments)),
  ("automation-setup", |s| detached(s, automation_setup)),
  ("automation-thread", |s| detached(s, automation_thread)),
  ("automations", |s| detached(s, automations)),
  ("automations-empty", |s| detached(s, automations_empty)),
  ("automations-picker", |s| detached(s, automations_picker)),
  ("branches", |s| detached(s, branches)),
  ("checkout", |s| detached(s, checkout)),
  ("checkout-commit", |s| detached(s, checkout_commit)),
  ("checkout-rewind", |s| detached(s, checkout_rewind)),
  ("checkout-shared", |s| detached(s, checkout_shared)),
  ("clone-project", |s| detached(s, clone_project)),
  ("clones", |s| detached(s, clones)),
  ("commit", |s| detached(s, commit)),
  ("commit-default", |s| detached(s, commit_default)),
  ("commit-generating", |s| detached(s, commit_generating)),
  ("compaction", |s| detached(s, compaction)),
  ("defaults", |s| detached(s, defaults)),
  ("delete-confirm", |s| detached(s, delete_confirm)),
  ("demo", |s| detached(s, demo)),
  ("diff-error", |s| detached(s, diff_error)),
  ("drafts", |s| detached(s, drafts)),
  ("empty", |s| detached(s, empty)),
  ("failed", |s| detached(s, failed)),
  ("file", |s| detached(s, file)),
  ("file-preview", |s| detached(s, file_preview)),
  ("file-tree", |s| detached(s, file_tree)),
  ("find", |s| detached(s, find)),
  ("fork", |s| detached(s, fork)),
  ("fork-source", |s| detached(s, fork_source)),
  ("fresh", |s| detached(s, fresh)),
  ("git-options", |s| detached(s, git_options)),
  ("hero", |s| detached(s, hero)),
  ("inbox", |s| detached(s, inbox)),
  ("inspector", |s| detached(s, inspector)),
  ("jobs", |s| detached(s, jobs)),
  ("keybindings", |s| detached(s, keybindings)),
  ("launcher", |s| detached(s, launcher)),
  ("limited", |s| detached(s, limited)),
  ("linked-draft", |s| detached(s, linked_draft)),
  ("linked-prompt", |s| detached(s, linked_prompt)),
  ("loading", |s| detached(s, loading)),
  ("machine", |s| detached(s, machine)),
  ("mcp-server-add", |s| detached(s, mcp_server_add)),
  ("mcp-server-edit", |s| detached(s, mcp_server_edit)),
  ("mcp-server-refused", |s| detached(s, mcp_server_refused)),
  ("mcp-servers", |s| detached(s, mcp_servers)),
  ("mcp-servers-empty", |s| detached(s, mcp_servers_empty)),
  ("minimap", |s| detached(s, minimap)),
  ("multi-select", |s| detached(s, multi_select)),
  ("multiline", |s| detached(s, multiline)),
  ("new-project", |s| detached(s, new_project)),
  ("no-turns", |s| detached(s, no_turns)),
  ("palette", |s| detached(s, palette)),
  ("palette-messages", |s| detached(s, palette_messages)),
  ("palette-projects", |s| detached(s, palette_projects)),
  ("palette-themes", |s| detached(s, palette_themes)),
  ("paused", |s| detached(s, paused)),
  ("permissions", |s| detached(s, permissions)),
  ("picker", |s| detached(s, picker)),
  ("picker-setup", |s| detached(s, picker_setup)),
  ("placement", |s| detached(s, placement)),
  ("provider-add", |s| detached(s, provider_add)),
  ("provider-add-refused", |s| {
    detached(s, provider_add_refused);
  }),
  ("provider-edit", |s| detached(s, provider_edit)),
  ("provider-edit-refused", |s| {
    detached(s, provider_edit_refused);
  }),
  ("providers", |s| detached(s, providers)),
  ("pull-request", |s| detached(s, pull_request)),
  ("pull-request-draft", |s| detached(s, pull_request_draft)),
  ("pull-request-merged", |s| detached(s, pull_request_merged)),
  ("push-failed", |s| detached(s, push_failed)),
  ("question", |s| detached(s, question)),
  ("question-answered", |s| detached(s, question_answered)),
  ("question-input", |s| detached(s, question_input)),
  ("queued", |s| detached(s, queued)),
  ("queued-many", |s| detached(s, queued_many)),
  ("reading", |s| detached(s, reading)),
  ("readme", |s| detached(s, readme)),
  ("receipts", |s| detached(s, receipts)),
  ("remove-confirm", |s| detached(s, remove_confirm)),
  ("reply-image", |s| detached(s, reply_image)),
  ("reply-video", |s| detached(s, reply_video)),
  ("retry", |s| detached(s, retry)),
  ("review", |s| detached(s, review)),
  ("rewind", |s| detached(s, rewind)),
  ("settings", |s| detached(s, settings)),
  ("settled", |s| detached(s, settled)),
  ("setup", |s| detached(s, setup)),
  ("setup-cancelled", |s| detached(s, setup_cancelled)),
  ("setup-failed", |s| detached(s, setup_failed)),
  ("sheet", |s| detached(s, sheet)),
  ("shell", |s| detached(s, shell)),
  ("side-chat", |s| detached(s, side_chat)),
  ("side-chat-main", |s| detached(s, side_chat_main)),
  ("sidebar", |s| detached(s, sidebar)),
  ("sidebar-flat", |s| detached(s, sidebar_flat)),
  ("sidebar-scoped", |s| detached(s, sidebar_scoped)),
  ("sidebar-settled", |s| detached(s, sidebar_settled)),
  ("signed-out", |s| detached(s, signed_out)),
  ("slash", |s| detached(s, slash)),
  ("stress", |s| detached(s, stress)),
  ("stress-approval", |s| detached(s, stress_approval)),
  ("suggestion", |s| detached(s, suggestion)),
  ("summary", |s| detached(s, summary)),
  ("tasks", |s| detached(s, tasks)),
  ("terminal", |s| detached(s, terminal)),
  ("terminal-close", |s| detached(s, terminal_close)),
  ("terminal-find", |s| detached(s, terminal_find)),
  ("terminal-scrollback", |s| detached(s, terminal_scrollback)),
  ("terminal-split", |s| detached(s, terminal_split)),
  ("themes", |s| detached(s, themes)),
  ("thinking", |s| detached(s, thinking)),
  ("threads", |s| detached(s, threads)),
  ("tool-diff", |s| detached(s, tool_diff)),
  ("tools", |s| detached(s, tools)),
  ("triage", |s| detached(s, triage)),
  ("turn", |s| detached(s, turn)),
  ("usage", |s| detached(s, usage)),
  ("usage-empty", |s| detached(s, usage_empty)),
  ("usage-limits", |s| detached(s, usage_limits)),
  ("video", |s| detached(s, video)),
  ("video-viewer", |s| detached(s, video_viewer)),
  ("welcome", |s| detached(s, welcome)),
  ("woken", |s| detached(s, woken)),
  ("worklog", |s| detached(s, worklog)),
  ("worktrees", |s| detached(s, worktrees)),
];

const SECOND: i64 = 1000;

const SECRETS_REFUSED: &str = "failed to access secrets at \
                               `/Users/someone/mikage/secrets.json`: \
                               Permission denied (os error 13)";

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
  spares: vec::IntoIter<ThreadId>,
}

impl Demo {
  fn spare(&mut self) -> ThreadId {
    self.spares.next().unwrap()
  }
}

struct Turn<'a> {
  attachments: Vec<Attachment>,
  end: Option<(i64, RunState, Vec<Item>)>,
  fresh: bool,
  origin: Origin,
  prompt: &'a str,
  session: SessionId,
  started: i64,
  usage: Option<Usage>,
}

impl<'a> Turn<'a> {
  fn attach(self, attachment: Attachment) -> Self {
    Self {
      attachments: vec![attachment],
      ..self
    }
  }

  fn completed(self, ended: i64, items: Vec<Item>) -> Self {
    self.ended(
      ended,
      RunState::Completed {
        stop_reason: StopReason::EndTurn,
      },
      items,
    )
  }

  fn ended(self, ended: i64, state: RunState, items: Vec<Item>) -> Self {
    Self {
      end: Some((ended, state, items)),
      ..self
    }
  }

  fn fresh(self) -> Self {
    Self {
      fresh: true,
      ..self
    }
  }

  fn new(session: SessionId, prompt: &'a str, started: i64) -> Self {
    Self {
      attachments: Vec::new(),
      end: None,
      fresh: false,
      origin: Origin::User,
      prompt,
      session,
      started,
      usage: None,
    }
  }

  fn origin(self, origin: Origin) -> Self {
    Self { origin, ..self }
  }

  fn play(self, s: &mut State, now: i64) -> RunId {
    let started = now - self.started;

    let id = id_at(started);

    let thread = s.model.sessions()[&self.session].thread;

    for event in [
      Event::RunQueued {
        attachments: self.attachments,
        fresh: self.fresh,
        id,
        origin: self.origin,
        prompt: self.prompt.into(),
        steer: false,
        thread,
      },
      Event::RunCheckpointed {
        checkpoint: id.to_string(),
        id,
      },
      Event::RunStarted {
        id,
        prompt: self.prompt.into(),
        session: self.session,
      },
    ] {
      apply(s, &event);
    }

    if let Some(usage) = self.usage {
      apply(
        s,
        &Event::UsageRecorded {
          at: Timestamp::from(started),
          run: id,
          usage,
        },
      );
    }

    s.timings.insert(
      id,
      Timing {
        ended: self.end.as_ref().map(|(ended, ..)| now - ended),
        started,
      },
    );

    let Some((_, state, items)) = self.end else {
      return id;
    };

    let content = items
      .iter()
      .flat_map(|item| match item {
        Item::ToolCall { detail, .. } => detail.content.clone(),
        Item::Compaction { .. }
        | Item::Message { .. }
        | Item::Plan { .. }
        | Item::Retry(_)
        | Item::Thought { .. } => Vec::new(),
      })
      .collect::<Vec<ToolContent>>();

    let files = Change::files(&content, &s.model.threads()[&thread].worktree)
      .iter()
      .map(FileDiff::change)
      .collect();

    let transcript = items.into();

    let end = match state {
      RunState::Completed { stop_reason } => Event::RunCompleted {
        id,
        stop_reason,
        transcript,
      },
      RunState::Failed { message } => Event::RunFailed {
        id,
        message,
        transcript,
      },
      RunState::Limited { message, resets } => Event::RunLimited {
        id,
        message,
        resets,
        transcript,
      },
      RunState::Cancelled | RunState::Queued | RunState::Running => {
        unreachable!("a played turn completes, fails or hits a limit")
      }
    };

    for event in [
      Event::RunDiffed {
        checkpoint: format!("{id}-end"),
        files,
        id,
      },
      end,
    ] {
      apply(s, &event);
    }

    id
  }

  fn used(self, context: ContextWindow, cost: f64, tokens: Tokens) -> Self {
    Self {
      usage: Some(Usage {
        context: Some(context),
        cost: Some(Cost {
          amount: cost,
          currency: "USD".into(),
        }),
        model: None,
        tokens,
      }),
      ..self
    }
  }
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
  let mut demo = opened(s);

  let project = s.project().unwrap();

  let (thread, session) =
    thread(s, demo.spare(), project, "Match the hero", None);

  let attachment = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icon.png")
    .parse::<Attachment>()
    .unwrap();

  Turn::new(session, "Match the hero to this.", MINUTE)
    .attach(attachment.clone())
    .completed(
      20 * SECOND,
      vec![message("Matched the spacing and colours.")],
    )
    .play(s, unix_ms());

  s.select(Selection::Thread(thread));

  s.attach([attachment]);

  s.composed_mut().text =
    TextEdit::new("Keep the spacing from the screenshot.");
}

pub(crate) fn automation_setup(s: &mut State) {
  let mut demo = automated(s);

  let project = named(s, "mikage").unwrap();

  let request = Example::Commits.text();

  let (thread, session) = thread(s, demo.spare(), project, request, None);

  Turn::new(
    session,
    &AutomationDraft::setup(
      request,
      &s.model.settings().harness(Some(project)),
      &BTreeMap::new(),
    ),
    2 * MINUTE,
  )
  .completed(
    MINUTE,
    vec![
      tool(ToolCallStatus::Completed, "create_automation"),
      message(
        "Done. “Summarise yesterday's commits” runs on weekdays at 9:00 AM \
         server time and posts in this thread. Tell me here to change it; \
         pause or delete it from Scheduled.",
      ),
    ],
  )
  .play(s, unix_ms());

  s.select(Selection::Thread(thread));
}

pub(crate) fn automation_thread(s: &mut State) {
  automation_setup(s);

  let Selection::Thread(thread) = s.selection else {
    return;
  };

  let now = unix_ms();

  let session = session(s, thread);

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

  apply(
    s,
    &Event::AutomationCreated {
      id: automation,
      next: spec.schedule.next(Timestamp::from(now), &Utc),
      spec: spec.clone(),
      thread: Some(thread),
    },
  );

  let run = Turn::new(session, &spec.prompt, MINUTE)
    .origin(Origin::Automation { automation })
    .completed(
      30 * SECOND,
      vec![message(
        "- Lay the app out for phones and size the site's demo for them\n\
         - Glide transcript folds open and shut\n\
         - Set the app icon once the first frame is ready",
      )],
    )
    .play(s, now);

  apply(
    s,
    &Event::AutomationTriggered {
      id: automation,
      next: spec.schedule.next(Timestamp::from(now), &Utc),
      run,
      thread,
    },
  );
}

fn automated(s: &mut State) -> Demo {
  let demo = populate(s);

  let site = named(s, "site").unwrap();

  for event in demo::script::automations(demo.project, site, unix_ms()) {
    apply(s, &event);
  }

  s.select(Selection::Automations);

  demo
}

pub(crate) fn automations(s: &mut State) {
  automated(s);
}

pub(crate) fn automations_empty(s: &mut State) {
  populate(s);

  s.select(Selection::Automations);
}

pub(crate) fn automations_picker(s: &mut State) {
  automations(s);

  s.open_popover(Popover::Picker(Picker::default()));
}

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

  s.dialog = s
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

  s.dialog = Some(Dialog::Commit(CommitDialog {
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

  s.streams.insert(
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

pub(crate) fn defaults(s: &mut State) {
  picker(s);
  s.choose_model(
    "codex".parse().unwrap(),
    "model".into(),
    "gpt-6.2-sol".into(),
  );
}

pub(crate) fn delete_confirm(s: &mut State) {
  demo(s);
  s.dialog = s
    .thread()
    .map(|thread| Dialog::Confirm(Confirm::DeleteThreads(vec![thread])));
}

pub(crate) fn demo(s: &mut State) {
  opened(s);
}

fn opened(s: &mut State) -> Demo {
  let demo = populate(s);
  s.select(Selection::Thread(demo.main));
  demo
}

pub(crate) fn diff_error(s: &mut State) {
  inspector(s);

  let thread = s.thread().unwrap();

  s.diff.options.base = Some("origin/main".into());

  s.diff.show(thread, Scope::Changes, &[]);

  s.diff.error = Some("no common commit between `origin/main` and HEAD".into());
}

pub(crate) fn about(s: &mut State) {
  demo(s);

  s.releases = Some(Arc::new(Canned(Some(s.version.next()))));

  s.folders = Some(Folders {
    config: "/config".into(),
    data: "/data".into(),
  });

  s.modal = Some(Modal::Settings(Pane::About));
}

pub(crate) fn about_command(s: &mut State) {
  about(s);

  s.install = Install::Homebrew;

  s.preferences.latest_release = Some(s.version.next());
}

fn about_downloading(s: &mut State) {
  upgrade(s, |version| {
    Some(Updates::Downloading {
      percent: Some(42),
      version,
    })
  });
}

fn about_ready(s: &mut State) {
  upgrade(s, |version| Some(Updates::Ready(version)));
}

fn about_refused(s: &mut State) {
  upgrade(s, |_| {
    Some(Updates::Refused(
      "Move mikage to Applications so it can update itself.".into(),
    ))
  });
}

fn about_restart(s: &mut State) {
  about_ready(s);

  s.dialog = Some(Dialog::Confirm(Confirm::Restart));
}

fn about_update(s: &mut State) {
  upgrade(s, |_| None);
}

pub(crate) fn add_project(s: &mut State) {
  demo(s);

  s.palette = Some(CommandPalette {
    page: Some(Page::Sources),
    ..CommandPalette::default()
  });
}

pub(crate) fn clone_project(s: &mut State) {
  demo(s);

  let mut form = AddProject::new(AddKind::Clone, &s.projects_folder());

  form.subject = TextEdit::new("https://example.com/acme/rocket.git");

  form.retarget();

  s.dialog = Some(Dialog::AddProject(form));
}

pub(crate) fn clones(s: &mut State) {
  hero(s);

  let (cloning, failed) = (CloneId::generate(), CloneId::generate());

  for event in [
    Event::CloneStarted {
      id: cloning,
      root: "~/src/rocket".into(),
      url: "https://example.com/acme/rocket.git".parse().unwrap(),
    },
    Event::CloneProgressed {
      id: cloning,
      percent: Some(40),
      stage: CloneStage::Receiving,
    },
    Event::CloneStarted {
      id: failed,
      root: "~/src/lander".into(),
      url: "https://example.com/acme/lander.git".parse().unwrap(),
    },
    Event::CloneFailed {
      id: failed,
      message: "fatal: repository 'https://example.com/acme/lander.git/' \
                not found"
        .into(),
    },
  ] {
    apply(s, &event);
  }

  s.cloned = s.projects_by_name().into_iter().skip(1).collect();
}

fn detached(s: &mut State, scene: fn(&mut State)) {
  s.editors = vec![Editor::Zed, Editor::Finder];
  s.mode = Mode::Scene;
  scene(s);
}

pub(crate) fn drafts(s: &mut State) {
  demo(s);

  for key in [
    DraftKey::Hero,
    DraftKey::Thread(titled(s, "Tidy error types")),
  ] {
    s.drafts.entry(key).or_default().text =
      TextEdit::new("Keep the old names as aliases.");
  }
}

pub(crate) fn empty(s: &mut State) {
  builtins(s);

  for info in s.harnesses.clone() {
    apply(
      s,
      &Event::HarnessProbed {
        harness: info.name,
        probe: Probe::new(ProbeStatus::Missing),
      },
    );
  }
}

pub(crate) fn failed(s: &mut State) {
  let demo = populate(s);
  s.select(Selection::Thread(demo.failed));
}

pub(crate) fn file(s: &mut State) {
  const PATH: &str = "crates/mikage-ui/src/component/sidebar.rs";

  inspector(s);

  let thread = s.thread().unwrap();

  read(s, thread, PATH);

  let quote = Quote::new(
    &s.file.state.files()[0],
    LineRange::line(0, LineRef::new(diff::Side::New, 8)),
    DiffMode::Split,
    None,
  );

  let review = s.review_mut(thread);

  review.writing = Some(CommentBox {
    text: TextEdit::new("Should a pinned thread sort first?"),
    ..CommentBox::new(quote.unwrap())
  });

  review.save();

  s.settle_review();
}

pub(crate) fn file_preview(s: &mut State) {
  inspector(s);

  let thread = s.thread().unwrap();

  read(s, thread, "README.md");

  s.file.rendered = true;
}

pub(crate) fn file_tree(s: &mut State) {
  demo(s);

  let thread = s.thread().unwrap();

  s.preferences.inspector = Visibility::Shown;

  s.preferences.file_tree = Visibility::Shown;

  s.diff.show(
    thread,
    Scope::Changes,
    &[
      FileDiff {
        additions: 3,
        deletions: 1,
        patch: "diff --git a/crates/mikage-ui/src/component/sidebar.rs b/crates/mikage-ui/src/component/sidebar.rs\n--- a/crates/mikage-ui/src/component/sidebar.rs\n+++ b/crates/mikage-ui/src/component/sidebar.rs\n@@ -40,7 +40,9 @@ pub fn sidebar(s: &State) -> El {\n   col()\n-    .w(WIDTH)\n+    .split(SplitView::new(\"sidebar\"))\n+    .min_w(MIN)\n+    .max_w(MAX)\n     .children(rows)\n".into(),
        path: "crates/mikage-ui/src/component/sidebar.rs".into(),
        truncated: false,
      },
      FileDiff {
        additions: 4,
        deletions: 0,
        patch: "diff --git a/crates/mikage-ui/src/split_view.rs b/crates/mikage-ui/src/split_view.rs\nnew file mode 100644\n--- /dev/null\n+++ b/crates/mikage-ui/src/split_view.rs\n@@ -0,0 +1,4 @@\n+pub struct SplitView {\n+  key: &'static str,\n+  width: f32,\n+}\n".into(),
        path: "crates/mikage-ui/src/split_view.rs".into(),
        truncated: false,
      },
      FileDiff {
        additions: 5,
        deletions: 0,
        patch: "diff --git a/crates/mikage-ui/tests/split_view.rs b/crates/mikage-ui/tests/split_view.rs\nnew file mode 100644\n--- /dev/null\n+++ b/crates/mikage-ui/tests/split_view.rs\n@@ -0,0 +1,5 @@\n+#[test]\n+fn clamps() {\n+  let view = SplitView::new(\"sidebar\");\n+  assert_eq!(view.resize(0.0), MIN);\n+}\n".into(),
        path: "crates/mikage-ui/tests/split_view.rs".into(),
        truncated: false,
      },
      FileDiff {
        additions: 1,
        deletions: 1,
        patch: "diff --git a/etc/flows.md b/etc/flows.md\n--- a/etc/flows.md\n+++ b/etc/flows.md\n@@ -12,3 +12,3 @@\n Behaviour: the sidebar lists projects and threads.\n-Its width is fixed.\n+Dragging its edge resizes it through a SplitView.\n \n".into(),
        path: "etc/flows.md".into(),
        truncated: false,
      },
    ],
  );

  s.diff.toggle(0);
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
    Scope::Changes,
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
    &Event::RunQueued {
      attachments: Vec::new(),
      fresh: false,
      id: id_at(now - MINUTE),
      origin: Origin::User,
      prompt: "Then add a test for long titles".into(),
      steer: false,
      thread,
    },
  );

  apply(s, &Event::QueuePaused { thread });

  s.select(Selection::Thread(thread));
}

pub(crate) fn linked_draft(s: &mut State) {
  hero(s);

  s.composed_mut().text = TextEdit::new("Keep the old names as aliases.");

  s.linked = Some(Linked::Waiting(
    "Write release notes for the next version".parse().unwrap(),
  ));
}

pub(crate) fn linked_prompt(s: &mut State) {
  hero(s);

  s.composed_mut().text =
    TextEdit::new("Write release notes for the next version");

  s.linked = Some(Linked::Placed(2));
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

pub(crate) fn mcp_server_add(s: &mut State) {
  mcp_servers(s);

  s.add_mcp_server();

  let form = s.mcp_form_mut();

  form.name = TextEdit::new("github");

  form.instance.program = TextEdit::new("npx");

  form.instance.args = ["-y", "@modelcontextprotocol/server-github"]
    .map(TextEdit::new)
    .into();

  form.instance.variables = vec![Variable {
    hidden: SecretInput::new("foo"),
    ..Variable::stored("GITHUB_TOKEN")
  }];
}

pub(crate) fn mcp_server_edit(s: &mut State) {
  mcp_servers(s);

  s.edit_mcp_server(&"docs".parse().unwrap());
}

pub(crate) fn mcp_server_refused(s: &mut State) {
  mcp_server_add(s);

  s.mcp_form_mut().instance.phase = FormPhase::Refused(
    "setting `mcp.github.command` cannot be set while `mcp.github.url` is: \
     an MCP server has a command or a URL, not both"
      .into(),
  );
}

pub(crate) fn mcp_servers(s: &mut State) {
  demo(s);

  for (key, value) in [
    (
      "mcp.docs.url",
      SettingValue::from("https://docs.foo.test/mcp"),
    ),
    ("mcp.docs.header.Authorization", SettingValue::Bool(true)),
    ("mcp.files.command", "npx".into()),
    (
      "mcp.files.args",
      vec![
        "-y".to_owned(),
        "@modelcontextprotocol/server-filesystem".to_owned(),
        ".".to_owned(),
      ]
      .into(),
    ),
    ("mcp.postgres.command", "uvx".into()),
    ("mcp.postgres.args", vec!["postgres-mcp".to_owned()].into()),
    ("mcp.postgres.secret.DATABASE_URL", SettingValue::Bool(true)),
    ("mcp.postgres.enabled", SettingValue::Bool(false)),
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

  s.modal = Some(Modal::Settings(Pane::Tools));
}

pub(crate) fn mcp_servers_empty(s: &mut State) {
  demo(s);

  s.modal = Some(Modal::Settings(Pane::Tools));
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

pub(crate) fn multi_select(s: &mut State) {
  sidebar(s);

  let rows = s.row_threads();

  s.batch.extend(rows[3], &rows, Some(rows[1]));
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

pub(crate) fn palette_messages(s: &mut State) {
  demo(s);

  s.palette = Some(CommandPalette {
    query: TextEdit::new("the"),
    ..CommandPalette::default()
  });

  s.search_messages();
}

pub(crate) fn new_project(s: &mut State) {
  demo(s);

  let mut form = AddProject::new(AddKind::New, &s.projects_folder());

  form.subject = TextEdit::new("rocket");

  s.dialog = Some(Dialog::AddProject(form));
}

pub(crate) fn palette_projects(s: &mut State) {
  demo(s);

  s.palette = Some(CommandPalette {
    page: Some(Page::Projects),
    ..CommandPalette::default()
  });
}

pub(crate) fn palette_themes(s: &mut State) {
  themes(s);

  s.modal = None;

  s.choose_theme("paper", None);

  s.palette = Some(CommandPalette {
    page: Some(Page::Theme),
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

pub(crate) fn slash(s: &mut State) {
  demo(s);

  let thread = titled(s, "Write release notes");

  s.select(Selection::Thread(thread));

  s.composed_mut().text = TextEdit::new("/re");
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

  s.composed_mut().text = TextEdit::default();
}

pub(crate) fn permissions(s: &mut State) {
  hero(s);
  s.open_popover(Popover::Permissions);
}

pub(crate) fn picker(s: &mut State) {
  let demo = populate(s);

  let models = demo::script::config(
    ("model", Category::Model, "Model"),
    "opus",
    &[
      ("opus", "Claude Opus 5.5"),
      ("sonnet", "Claude Sonnet 5.5"),
      ("fable", "Claude Fable 5.2"),
      ("haiku", "Claude Haiku 5.5"),
      ("opus-5", "Claude Opus 5"),
      ("sonnet-5", "Claude Sonnet 5"),
    ],
  );

  let speed = demo::script::config(
    ("speed", Category::Speed, "Speed"),
    "standard",
    &[("standard", "Standard"), ("fast", "Fast")],
  );

  for (harness, models) in [("claude-code", Some(models)), ("codex", None)] {
    let harness = harness.parse::<HarnessName>().unwrap();

    let id = SessionId::generate();

    let mut options = demo::script::options(&harness);

    options.push(speed.clone());

    if let Some(models) = models {
      options[0] = models;
    }

    apply(
      s,
      &Event::SessionStarted {
        capabilities: Capabilities::default(),
        harness,
        id,
        native: None,
        since: None,
        thread: demo.bench,
      },
    );

    apply(s, &Event::SessionConfigured { id, options });

    apply(s, &Event::SessionEnded { id });
  }

  s.select(Selection::Project(demo.project));

  s.open_popover(Popover::Picker(Picker::default()));
}

pub(crate) fn placement(s: &mut State) {
  hero(s);
  list_branches(s, s.hero().unwrap());
  s.open_popover(Popover::Placement);
}

pub(crate) fn picker_setup(s: &mut State) {
  picker(s);

  probes(s);

  s.open_popover(Popover::Picker(Picker {
    rail: Rail::Harness("codex".parse().unwrap()),
    ..Picker::default()
  }));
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

  let (id, _) = s.question(s.thread().unwrap()).unwrap();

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

fn preparing(s: &mut State, thread: ThreadId, stages: Vec<(i64, Event)>) {
  let now = unix_ms();

  let created = vec![
    (
      15 * SECOND,
      Event::ThreadCreated {
        id: thread,
        parent: None,
        pending: true,
        project: named(s, "mikage").unwrap(),
        title: "Bump the toolchain".into(),
        worktree: "/data/worktrees/bump-the-toolchain".into(),
      },
    ),
    (
      15 * SECOND,
      Event::RunQueued {
        attachments: Vec::new(),
        fresh: false,
        id: id_at(now - 15 * SECOND),
        origin: Origin::User,
        prompt: "Bump the toolchain to the latest stable and fix what breaks."
          .into(),
        steer: false,
        thread,
      },
    ),
  ];

  for (ago, event) in created.into_iter().chain(stages) {
    s.model
      .apply_at(&event, Some(Timestamp::from(now - ago)))
      .unwrap();
  }

  s.select(Selection::Thread(thread));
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
        fresh: false,
        id: id_at(unix_ms() - MINUTE + i64::try_from(index).unwrap()),
        origin: Origin::User,
        prompt: prompt.into(),
        steer: false,
        thread: demo.bench,
      },
    );
  }

  s.select(Selection::Thread(demo.bench));

  s.composed_mut().text = TextEdit::new("Skip the warmup pass.");
}

pub(crate) fn queued_many(s: &mut State) {
  queued(s);

  let thread = s.thread().unwrap();

  for (index, prompt) in
    ["Check the numbers on a cold cache.", "Open a pull request."]
      .into_iter()
      .enumerate()
  {
    apply(
      s,
      &Event::RunQueued {
        attachments: Vec::new(),
        fresh: false,
        id: id_at(unix_ms() - MINUTE / 2 + i64::try_from(index).unwrap()),
        origin: Origin::User,
        prompt: prompt.into(),
        steer: false,
        thread,
      },
    );
  }

  s.composed_mut().text = TextEdit::default();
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

pub(crate) fn reading(s: &mut State) {
  explained(s);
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

pub(crate) fn remove_confirm(s: &mut State) {
  demo(s);
  s.dialog = named(s, "site")
    .map(|project| Dialog::Confirm(Confirm::RemoveProject(project)));
}

pub(crate) fn reply_image(s: &mut State) {
  let mut demo = opened(s);

  let project = s.project().unwrap();

  let (thread, session) =
    thread(s, demo.spare(), project, "Draw the app icon", None);

  Turn::new(session, "Draw the app icon and show it to me.", MINUTE)
    .completed(
      20 * SECOND,
      vec![message(concat!(
        "Here is the icon at 512 pixels:\n\n![The app icon](<",
        env!("CARGO_MANIFEST_DIR"),
        "/assets/icon.png>)\n\nIt keeps the ghost centred on a dark square.",
      ))],
    )
    .play(s, unix_ms());

  s.select(Selection::Thread(thread));
}

pub(crate) fn reply_video(s: &mut State) {
  let mut demo = opened(s);

  let project = s.project().unwrap();

  let (thread, session) =
    thread(s, demo.spare(), project, "Record the animation", None);

  Turn::new(session, "Record the animation and show it to me.", MINUTE)
    .completed(
      20 * SECOND,
      vec![message(concat!(
        "Here is the recording:\n\n![The animation](<",
        env!("CARGO_MANIFEST_DIR"),
        "/assets/clip.mp4>)\n\nThe dot crosses the frame in two seconds.",
      ))],
    )
    .play(s, unix_ms());

  s.select(Selection::Thread(thread));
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

  s.streams.insert(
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

fn read(s: &mut State, thread: ThreadId, path: &str) {
  let text = demo::script::file(path);

  s.file.open(thread, path.into());

  s.file.load(
    FileContents::Text {
      text: text.into(),
      truncated: false,
    },
    u64::try_from(text.len()).unwrap_or_default(),
  );

  s.front = Surface::File;
}

pub(crate) fn review(s: &mut State) {
  const COMMENTS: [(Range<u32>, &str); 2] = [
    (
      41..43,
      "Can the sidebar keep its width when the window is narrow?",
    ),
    (44..44, "Do the rows still scroll?"),
  ];

  inspector(s);

  let thread = s.thread().unwrap();

  for (lines, text) in COMMENTS {
    let at = |line| LineRef::new(diff::Side::New, line);

    let range = LineRange {
      end: at(lines.end),
      file: 0,
      start: at(lines.start),
    };

    let quote = Quote::new(
      &s.diff.state.files()[0],
      range,
      DiffMode::Unified,
      Some(Scope::Changes),
    );

    let review = s.review_mut(thread);

    review.save();

    review.writing = Some(CommentBox {
      text: TextEdit::new(text),
      ..CommentBox::new(quote.unwrap())
    });
  }

  s.settle_review();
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
          options: demo::script::options(&harness),
          ..Probe::new(ProbeStatus::Ready)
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

pub(crate) fn provider_add_refused(s: &mut State) {
  provider_add(s);

  s.add_next();

  s.add_next();

  let instance = &mut s.adding_mut().instance;

  instance.variables = vec![Variable {
    hidden: SecretInput::new("foo"),
    ..Variable::stored("ANTHROPIC_API_KEY")
  }];

  instance.phase = FormPhase::Refused(SECRETS_REFUSED.into());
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

pub(crate) fn provider_edit_refused(s: &mut State) {
  provider_edit(s);

  s.edit_instance(&"claude-code".parse().unwrap()).phase =
    FormPhase::Refused(SECRETS_REFUSED.into());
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

const SETUP: [&str; 2] = ["cargo fetch --locked", "npm ci --prefix www"];

pub(crate) fn setup(s: &mut State) {
  let thread = populate(s).spare();

  preparing(
    s,
    thread,
    vec![
      (
        14_600,
        Event::WorktreeProgressed {
          stage: WorktreeStage::Fetching,
          thread,
        },
      ),
      (
        13_200,
        Event::WorktreeProgressed {
          stage: WorktreeStage::CheckingOut,
          thread,
        },
      ),
      (
        11_400,
        Event::WorktreePlanned {
          commands: SETUP.map(str::to_owned).into(),
          thread,
        },
      ),
      (
        11_400,
        Event::WorktreeSetup {
          command: SETUP[0].into(),
          thread,
        },
      ),
    ],
  );

  s.tails.insert(
    thread,
    [
      "Downloaded serde v1.0.228",
      "Downloaded tokio v1.48.0",
      "Downloaded 212 crates (38.4MiB) in 9.81s",
    ]
    .map(str::to_owned)
    .into(),
  );
}

pub(crate) fn setup_cancelled(s: &mut State) {
  let thread = populate(s).spare();

  preparing(
    s,
    thread,
    vec![
      (
        13_200,
        Event::WorktreeProgressed {
          stage: WorktreeStage::CheckingOut,
          thread,
        },
      ),
      (
        11_400,
        Event::WorktreePlanned {
          commands: SETUP.map(str::to_owned).into(),
          thread,
        },
      ),
      (
        11_400,
        Event::WorktreeSetup {
          command: SETUP[0].into(),
          thread,
        },
      ),
      (3_000, Event::WorktreeCancelled { thread }),
    ],
  );

  let (run, _) = s.model.last_run(thread).unwrap();

  apply(
    s,
    &Event::RunFailed {
      id: run,
      message: format!(
        "worktree for thread `{thread}` failed: setup was cancelled"
      ),
      transcript: Transcript::default(),
    },
  );
}

pub(crate) fn setup_failed(s: &mut State) {
  let thread = populate(s).spare();

  preparing(
    s,
    thread,
    vec![
      (
        13_200,
        Event::WorktreeProgressed {
          stage: WorktreeStage::CheckingOut,
          thread,
        },
      ),
      (
        11_400,
        Event::WorktreePlanned {
          commands: SETUP.map(str::to_owned).into(),
          thread,
        },
      ),
      (
        11_400,
        Event::WorktreeSetup {
          command: SETUP[0].into(),
          thread,
        },
      ),
      (
        3_000,
        Event::WorktreeFailed {
          message: format!(
            "setup command `{}` failed with exit status: 101\nerror: failed \
             to get `serde` as a dependency of package `mikage`\nCaused by: \
             the lock file needs to be updated but --locked was passed",
            SETUP[0],
          ),
          thread,
        },
      ),
    ],
  );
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
  };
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

pub(crate) fn threads(s: &mut State) {
  picker(s);

  s.close_popover();

  let project = s.projects()[0];

  let option = |option: &str| SettingKey::Option {
    harness: "codex".parse().unwrap(),
    option: option.into(),
  };

  for (project, key, value) in [
    (None, SettingKey::Harness, "codex".into()),
    (None, option("model"), "gpt-6.2-sol".into()),
    (Some(project), option("effort"), "max".into()),
    (
      Some(project),
      SettingKey::SettleInactive,
      SettingValue::Integer(14),
    ),
  ] {
    apply(
      s,
      &Event::SettingChanged {
        key,
        scope: project.into(),
        value: Some(value),
      },
    );
  }

  s.settings_project = Some(project);

  s.modal = Some(Modal::Settings(Pane::Threads));
}

pub(crate) fn receipts(s: &mut State) {
  demo(s);

  let thread = titled(s, "Write release notes");

  let session = session(s, thread);

  s.select(Selection::Thread(thread));

  let run = Turn::new(
    session,
    "Clear the stale build, add the date to the notes, then publish them.",
    3 * MINUTE,
  )
  .play(s, unix_ms());

  let selected = |option: &str| {
    Some(ApprovalResponse::Selected {
      option: option.into(),
    })
  };

  let command =
    |command: &str| (ToolKind::Execute, json!({"command": command}));

  let steps = [
    (
      tool(ToolCallStatus::Completed, "Run cargo test"),
      "Clear the stale build",
      command("rm -rf target/debug"),
      demo::script::approvals(),
      selected("allow"),
    ),
    (
      tool(ToolCallStatus::Completed, "Read NOTES.md"),
      "Edit NOTES.md",
      (ToolKind::Edit, json!({"file_path": "NOTES.md"})),
      demo::script::approvals(),
      selected("always"),
    ),
    (
      tool(ToolCallStatus::Completed, "Edit NOTES.md"),
      "Which date should the notes carry?",
      (ToolKind::Other, json!({})),
      ["Today", "The day of the tag"]
        .into_iter()
        .map(|name| ApprovalOption {
          id: name.into(),
          kind: ApprovalOptionKind::Other,
          name: name.into(),
        })
        .collect(),
      selected("The day of the tag"),
    ),
    (
      tool(ToolCallStatus::Completed, "Run git tag"),
      "Publish the tag",
      command("git push --force origin v0.1.0"),
      demo::script::approvals(),
      selected(demo::script::REJECT),
    ),
    (
      tool(ToolCallStatus::Completed, "Run gh release list"),
      "Publish the notes",
      command("gh release create v0.1.0 --notes-file NOTES.md"),
      demo::script::approvals(),
      None,
    ),
  ];

  let mut items = Vec::new();

  for (item, title, (kind, input), options, response) in steps {
    apply(
      s,
      &Event::ItemUpdated {
        index: items.len(),
        item: item.clone(),
        run,
      },
    );

    items.push(item);

    let id = ApprovalId::generate();

    apply(
      s,
      &Event::ApprovalRequested {
        detail: ToolDetail {
          input: Some(input.to_string()),
          kind,
          ..ToolDetail::default()
        },
        id,
        input: false,
        options,
        session,
        title: title.into(),
      },
    );

    if let Some(response) = response {
      apply(s, &Event::ApprovalResolved { id, response });
    }

    if items.len() == 1 {
      s.expanded.insert(format!("approval-{id}/asked"));
    }
  }

  items.push(message(
    "The notes carry the tag's date. I left the tag and the release for you.",
  ));

  apply(
    s,
    &Event::RunCompleted {
      id: run,
      stop_reason: StopReason::EndTurn,
      transcript: items.into(),
    },
  );

  s.timings.insert(
    run,
    Timing {
      ended: Some(unix_ms() - 2 * MINUTE),
      started: unix_ms() - 3 * MINUTE,
    },
  );

  s.expanded.insert(format!("run-{run}/fold"));

  s.expanded.insert(format!("run-{run}/group-0"));
}

pub(crate) fn stress(s: &mut State) {
  stress_thread(s);
}

pub(crate) fn stress_approval(s: &mut State) {
  let session = stress_thread(s);

  let mut options = demo::script::approvals();

  options[1].name = format!("Always allow {STRESS_WORD}");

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
      options,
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
        since: None,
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
      0 => {
        Turn::new(session, STRESS_TITLES[index % STRESS_TITLES.len()], MINUTE)
          .play(s, now);
      }
      1 => {
        Turn::new(session, STRESS_WORD, 3 * MINUTE)
          .ended(
            2 * MINUTE,
            RunState::Failed {
              message: format!("harness exited with status 101: {STRESS_PATH}"),
            },
            Vec::new(),
          )
          .play(s, now);
      }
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
      options: vec![demo::script::config(
        ("model", Category::Model, "Model"),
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

  Turn::new(
    session,
    &format!(
      "{}\n\n{STRESS_WORD}\n{}",
      STRESS_TITLES[1], STRESS_TITLES[7]
    ),
    90 * MINUTE,
  )
  .completed(30 * MINUTE, items)
  .play(s, now);

  Turn::new(session, "", 20 * MINUTE)
    .ended(
      19 * MINUTE,
      RunState::Failed {
        message: format!(
          "harness exited with status 1:\n{STRESS_PATH}\n{}",
          STRESS_TITLES[7].repeat(3)
        ),
      },
      vec![tool(ToolCallStatus::Failed, STRESS_TITLES[1])],
    )
    .play(s, now);

  let live = Turn::new(session, STRESS_TITLES[4], 5 * MINUTE).play(s, now);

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
    let run = Turn::new(
      child_session,
      STRESS_TITLES[index % STRESS_TITLES.len()],
      4 * MINUTE,
    )
    .play(s, now);

    let task = TaskId::generate();

    apply(
      s,
      &Event::TaskCreated {
        child,
        id: task,
        parent: main,
        parent_run: Some(live),
        run,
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
        fresh: false,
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
        status: Some(PullRequestStatus {
          checks: Checks {
            failing: 123,
            passing: 456,
            pending: 789,
          },
          review: Some(ReviewDecision::ChangesRequested),
          state: PullRequestState::Draft,
        }),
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

  s.composed_mut().text = TextEdit::new(format!(
    "{}\n{STRESS_WORD}\n{}",
    STRESS_TITLES[1], STRESS_TITLES[4]
  ));

  s.error = Some(format!("{STRESS_WORD}: {}", STRESS_TITLES[7]));

  session
}

pub(crate) fn themes(s: &mut State) {
  settings(s);

  s.gallery.insert(Skin::new(
    "my-theme.json",
    "My theme",
    [Look::new(&Seed::new(Tone::Dark, 0x1a14_16ff, 0xe6c3_6aff))],
  ));
}

pub(crate) fn thinking(s: &mut State) {
  let demo = populate(s);
  s.select(Selection::Thread(demo.bench));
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

  s.streams.insert(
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

  s.dialog = s.thread().zip(s.drawer()).map(|(thread, drawer)| {
    Dialog::Confirm(Confirm::CloseTerminal {
      id: drawer.active,
      thread,
    })
  });
}

pub(crate) fn terminal_find(s: &mut State) {
  terminal_scrollback(s);

  let id = s.drawer().unwrap().active;

  s.find_text(Searched::Terminal(id), "error");

  let hit = s.hits().into_iter().next().unwrap();

  let terminal = s.terminal_mut(id).unwrap();

  terminal.selection = None;

  terminal.link = None;

  terminal.seek(&hit);

  s.find_mut().unwrap().current = Some(hit.spot);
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

fn apply(s: &mut State, event: &Event) {
  s.model.apply(event).unwrap();
}

fn builtins(s: &mut State) {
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

fn id_at(at: i64) -> RunId {
  RunId::generate_at(at.unsigned_abs())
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

  s.streams.insert(reconnect_run, items.into());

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

  s.streams.insert(
    bench_run,
    vec![thought("A 50k log should replay in well under a second.")].into(),
  );

  s.streams.insert(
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
    spares,
  }
}

fn session(s: &State, thread: ThreadId) -> SessionId {
  s.model
    .sessions()
    .iter()
    .find(|(_, session)| session.thread == thread)
    .map(|(id, _)| *id)
    .unwrap()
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
    Undo::Snoozed(vec![(titled(s, "Tidy error types"), None)]),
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

fn upgrade(s: &mut State, updates: fn(Version) -> Option<Updates>) {
  about(s);

  let updates = updates(s.version.next());

  s.preferences.latest_release = Some(s.version.next());

  s.updater = Some(Box::new(Rehearsal {
    playing: false,
    updates: updates.clone(),
  }));

  s.updates = updates.unwrap_or(Updates::Checked);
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

pub(crate) fn suggestion(s: &mut State) {
  fresh(s);

  s.composed_mut().fresh = false;

  let (run, _) = s.model.runs_of(s.thread().unwrap()).next_back().unwrap();

  apply(
    s,
    &Event::PromptSuggested {
      prompt: "Now test a log that ends mid-record.".into(),
      run,
    },
  );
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

pub(crate) fn video(s: &mut State) {
  let mut demo = opened(s);

  let project = s.project().unwrap();

  let (thread, session) =
    thread(s, demo.spare(), project, "Match the motion", None);

  let attachments = [
    concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icon.png"),
    concat!(env!("CARGO_MANIFEST_DIR"), "/assets/clip.mp4"),
  ]
  .map(|path| path.parse::<Attachment>().unwrap());

  Turn {
    attachments: attachments.to_vec(),
    ..Turn::new(session, "Match the motion in this recording.", MINUTE)
  }
  .completed(20 * SECOND, vec![message("Matched the easing and timing.")])
  .play(s, unix_ms());

  s.select(Selection::Thread(thread));

  s.attach(attachments);

  s.composed_mut().text = TextEdit::new("Slow the bounce down a little.");
}

pub(crate) fn video_viewer(s: &mut State) {
  video(s);

  let items = s.composed_mut().attachments.clone();

  s.open_viewer(items, 1);
}

pub(crate) fn welcome(s: &mut State) {
  builtins(s);

  probes(s);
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

pub(crate) fn worktrees(s: &mut State) {
  let mut demo = opened(s);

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

  let threads = [demo.spare(), demo.spare(), demo.spare()];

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

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn deterministic() {
    fn rows(scene: fn(&mut State)) -> Vec<String> {
      let mut state = State::new();

      scene(&mut state);

      state
        .rows()
        .into_iter()
        .map(|row| match row {
          Row::Project { id, .. } => state.model.projects()[&id].name.clone(),
          Row::Thread(id, _) => state.model.threads()[&id].title.clone(),
        })
        .collect()
    }

    for (name, scene) in SCENES {
      assert_eq!(rows(*scene), rows(*scene), "{name}");
    }
  }
}
