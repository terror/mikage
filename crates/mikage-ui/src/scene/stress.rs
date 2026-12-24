use super::*;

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

  s.activity.stream(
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
      &prompted(
        id_at(now - MINUTE + index),
        main,
        STRESS_TITLES[usize::try_from(index).unwrap()],
      ),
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

  s.attach(
    s.selection,
    (0..20).map(|index| {
      format!(
        "{STRESS_PATH}{index}.{}",
        if index % 2 == 0 { "png" } else { "rs" }
      )
      .parse()
      .unwrap()
    }),
  );

  s.composed_mut().text = TextEdit::new(format!(
    "{}\n{STRESS_WORD}\n{}",
    STRESS_TITLES[1], STRESS_TITLES[4]
  ));

  s.error = Some(format!("{STRESS_WORD}: {}", STRESS_TITLES[7]));

  session
}
