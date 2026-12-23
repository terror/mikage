use super::*;

pub(crate) const BRANCHES: [&str; 3] = ["main", "split-view", "release-0.1"];

pub(crate) const COMMIT: &str = "5f0c3e2a9b1d4c6e8f7a0b2c4d6e8f0a1b3c5d7e";

pub(crate) const FILES: [&str; 12] = [
  "Cargo.toml",
  "README.md",
  "crates/mikage-server/src/server.rs",
  "crates/mikage-server/tests/reconnect.rs",
  "crates/mikage-ui/src/component/sidebar.rs",
  "crates/mikage-ui/src/error.rs",
  "crates/mikage-ui/src/state.rs",
  "crates/mikage-ui/src/view.rs",
  "src/layouts/Base.astro",
  "src/pages/og/[slug].png.ts",
  "src/styles/global.css",
  "justfile",
];

pub(crate) const REJECT: &str = "reject";

pub(crate) const REMOTE: &str = "origin";

const CHUNK: usize = 3;

const HOUR: i64 = 60 * MINUTE;

const JUSTFILE: &str = "\
check:
  cargo fmt --all -- --check
  cargo clippy --workspace --all-targets
  cargo nextest run --workspace

e2e:
  cargo nextest run --profile e2e
";

const MANIFEST: &str = "\
[workspace]
members = [\"crates/*\"]
resolver = \"3\"

[workspace.package]
edition = \"2024\"
license = \"MIT\"
";

const MINUTE: i64 = 60 * SECOND;

const PACE: u64 = 45;

const README: &str = "\
# mikage

A native control plane for coding agents.

## Getting started

1. Run `mikage serve`.
2. Open a project and start a thread.
3. Review the changes before they land.

## Commands

| Command | What it does |
| --- | --- |
| `just check` | Format, lint and test |
| `just e2e` | Drive the app headlessly |

> Threads run in git worktrees, so your checkout stays clean.
";

const SECOND: i64 = 1000;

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

const SOURCE: &str = "\
use super::*;

const WIDTH: f32 = 260.0;

pub(crate) fn sidebar(s: &State, k: &Kit) -> El {
  let mut rows = threads(s, s.project);

  rows.sort_by_key(|row| (row.status.rank(), Reverse(row.id)));

  Reorder::new(rows)
    .key(|row| row.id)
    .spring(motion::GLIDE)
    .build(k)
    .w(WIDTH)
}

fn threads(s: &State, project: ProjectId) -> Vec<Row> {
  s.threads
    .iter()
    .filter(|thread| thread.project == project)
    .map(Row::from)
    .collect()
}
";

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

const SUGGESTION_DELAY: u64 = 900;

pub(crate) fn approvals() -> Vec<ApprovalOption> {
  vec![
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
      id: REJECT.into(),
      kind: ApprovalOptionKind::RejectOnce,
      name: "Reject".into(),
    },
  ]
}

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

fn chunks(text: &str, event: fn(String) -> AgentEvent) -> Vec<(u64, Beat)> {
  text
    .split_inclusive(' ')
    .collect::<Vec<&str>>()
    .chunks(CHUNK)
    .map(|words| (PACE, Beat::Update(event(words.concat()))))
    .collect()
}

pub(crate) fn commands() -> Vec<SlashCommand> {
  [
    ("review", "Review the current branch for bugs"),
    ("init", "Write an AGENTS.md for this repository"),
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
  .collect()
}

pub(crate) fn config(
  (id, category, name): (&str, Category, &str),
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

pub(crate) fn declined() -> VecDeque<(u64, Beat)> {
  message(
    "Okay, I left the tests alone. The change is in place, so run \
     them when you're ready.",
  )
  .into_iter()
  .chain([(300, Beat::Complete)])
  .collect()
}

fn diff(path: &str, old: Option<&str>, new: &str) -> FileDiff {
  let before = old.unwrap_or_default().lines().collect::<Vec<&str>>();

  let after = new.lines().collect::<Vec<&str>>();

  let prefix = before
    .iter()
    .zip(&after)
    .take_while(|(before, after)| before == after)
    .count();

  let suffix = before[prefix..]
    .iter()
    .rev()
    .zip(after[prefix..].iter().rev())
    .take_while(|(before, after)| before == after)
    .count();

  let removed = &before[prefix..before.len() - suffix];

  let added = &after[prefix..after.len() - suffix];

  let header = if old.is_some() {
    format!("--- a/{path}\n+++ b/{path}\n")
  } else {
    format!("new file mode 100644\n--- /dev/null\n+++ b/{path}\n")
  };

  let lines = before[..prefix]
    .iter()
    .map(|line| format!(" {line}"))
    .chain(removed.iter().map(|line| format!("-{line}")))
    .chain(added.iter().map(|line| format!("+{line}")))
    .chain(
      before[before.len() - suffix..]
        .iter()
        .map(|line| format!(" {line}")),
    )
    .collect::<Vec<String>>()
    .join("\n");

  FileDiff {
    additions: u64::try_from(added.len()).unwrap_or_default(),
    deletions: u64::try_from(removed.len()).unwrap_or_default(),
    patch: format!(
      "diff --git a/{path} b/{path}\n{header}@@ -{},{} +1,{} @@\n{lines}\n",
      usize::from(!before.is_empty()),
      before.len(),
      after.len(),
    ),
    path: path.into(),
    truncated: false,
  }
}

fn edit(path: &str, old: Option<&str>, new: &str) -> Vec<(u64, Beat)> {
  let detail = ToolDetail {
    content: vec![ToolContent::Diff {
      new: new.into(),
      old: old.map(String::from),
      path: path.into(),
    }],
    kind: ToolKind::Edit,
    locations: vec![path.into()],
    ..ToolDetail::default()
  };

  vec![
    (
      400,
      Beat::Update(AgentEvent::ToolCall {
        detail,
        id: format!("edit {path}"),
        status: ToolCallStatus::InProgress,
        title: format!("Edit {path}"),
      }),
    ),
    (
      700,
      Beat::Update(AgentEvent::ToolCallUpdate {
        detail: ToolDetail::default(),
        id: format!("edit {path}"),
        status: Some(ToolCallStatus::Completed),
        title: None,
      }),
    ),
    (200, Beat::Change(vec![diff(path, old, new)])),
  ]
}

pub(crate) fn file(path: &str) -> &'static str {
  let path = Utf8Path::new(path);

  match (path.file_name(), path.extension()) {
    (Some("Cargo.toml"), _) => MANIFEST,
    (Some("justfile"), _) => JUSTFILE,
    (_, Some("md")) => README,
    (_, Some("rs")) => SOURCE,
    _ => "",
  }
}

fn finish(
  stage: &mut Stage,
  session: SessionId,
  prompt: &str,
  beats: Vec<(u64, Beat)>,
  (started, ended): (i64, i64),
) -> RunId {
  let id = start(stage, session, prompt, started);

  for (_, beat) in beats {
    match beat {
      Beat::Change(diffs) => stage.change(id, diffs, ended),
      Beat::Summary(summary) => stage.summarize(id, summary),
      Beat::Update(event) => {
        stage.streams.entry(id).or_default().push(event);
      }
      Beat::Ask(_)
      | Beat::Complete
      | Beat::Schedule { .. }
      | Beat::Suggest(_)
      | Beat::Title(_) => {}
    }
  }

  let transcript = stage.streams.remove(&id).unwrap_or_default();

  stage.diff(id, ended);

  stage.emit(
    Event::RunCompleted {
      id,
      stop_reason: StopReason::EndTurn,
      transcript,
    },
    ended,
  );

  stage.summarized(id, ended);

  id
}

pub(crate) fn history(project: ProjectId, now: i64) -> Vec<Event> {
  let harnesses = [
    ("claude-code", "claude-opus-5-5", 1_000_000),
    ("codex", "gpt-6.3-astra", 258_400),
    ("pi", "deepseek-flash", 0),
  ];

  let mut seed = 0x2545_f491_u64;

  let mut random = |range: u64| {
    seed = seed
      .wrapping_mul(6_364_136_223_846_793_005)
      .wrapping_add(1_442_695_040_888_963_407);

    (seed >> 33) % range
  };

  let mut events = Vec::new();

  for (index, (harness, model, size)) in harnesses.into_iter().enumerate() {
    let thread = ThreadId::generate();

    let session = SessionId::generate();

    events.push(Event::ThreadCreated {
      id: thread,
      parent: None,
      pending: false,
      project,
      title: "Earlier work".into(),
      worktree: "/src/mikage".into(),
    });

    events.push(Event::SessionStarted {
      capabilities: Capabilities::default(),
      harness: harness.parse().unwrap(),
      id: session,
      native: None,
      since: None,
      thread,
    });

    for day in 0..90_i64 {
      let busy = [5, 4, 2][index];

      let runs = random(busy) + u64::from(day < 3);

      for run in 0..runs {
        let id = RunId::generate();

        let at = now
          - day * 24 * HOUR
          - i64::try_from(run * 2 + 1 + random(2)).unwrap_or_default() * HOUR
          - i64::try_from(random(60)).unwrap_or_default() * MINUTE;

        let input = 2_000 + random(30_000);

        let cache_read = 40_000 + random(400_000);

        let cache_write = 4_000 + random(40_000);

        let output = 800 + random(12_000);

        #[expect(clippy::cast_precision_loss)]
        let (tokens, cost) = match index {
          0 => (
            Tokens {
              cache_read,
              cache_write,
              input: input / 100,
              output,
              reasoning: 0,
            },
            Some(
              (input / 100) as f64 * 5e-6
                + cache_read as f64 * 0.5e-6
                + cache_write as f64 * 6.25e-6
                + output as f64 * 25e-6,
            ),
          ),
          1 => (
            Tokens {
              cache_read,
              cache_write: 0,
              input,
              output,
              reasoning: output / 3,
            },
            None,
          ),
          _ => (
            Tokens {
              cache_read: cache_read / 4,
              cache_write: 0,
              input: input / 2,
              output: output / 2,
              reasoning: 0,
            },
            Some(
              (input / 2) as f64 * 0.3e-6
                + (cache_read / 4) as f64 * 0.03e-6
                + (output / 2) as f64 * 1.2e-6,
            ),
          ),
        };

        events.extend([
          Event::RunStarted {
            id,
            prompt: "foo".into(),
            session,
          },
          Event::UsageRecorded {
            at: Timestamp::from(at),
            run: id,
            usage: Usage {
              context: (size > 0).then(|| ContextWindow {
                size,
                used: (cache_read + input).min(size),
              }),
              cost: cost.map(|amount| Cost {
                amount,
                currency: "USD".into(),
              }),
              model: Some(model.into()),
              tokens,
            },
          },
          Event::RunCompleted {
            id,
            stop_reason: StopReason::EndTurn,
            transcript: Transcript::default(),
          },
        ]);
      }
    }

    let meter =
      |id: &str, label: &str, used: f64, window: u64, resets: i64| QuotaMeter {
        id: id.into(),
        label: Some(label.into()),
        remaining: None,
        resets: Some(Timestamp::from(now + resets)),
        unit: None,
        used: Some(used),
        window: Some(window),
      };

    let pools = match index {
      0 => vec![
        QuotaPool {
          description: None,
          id: "plan".into(),
          label: Some("Plan usage".into()),
          meters: vec![
            meter(
              "session",
              "Session",
              34.0,
              5 * 3_600,
              3 * HOUR + 37 * MINUTE,
            ),
            meter("weekly", "Weekly limit", 61.0, 7 * 86_400, 85 * HOUR),
          ],
          state: Some(QuotaState::Available),
        },
        QuotaPool {
          description: Some("Turned off for this account".into()),
          id: "extra".into(),
          label: Some("Extra usage".into()),
          meters: Vec::new(),
          state: Some(QuotaState::Unavailable),
        },
      ],
      1 => vec![
        QuotaPool {
          description: None,
          id: "codex".into(),
          label: None,
          meters: vec![
            meter("primary", "5h limit", 92.0, 5 * 3_600, HOUR + 12 * MINUTE),
            meter("secondary", "Weekly limit", 46.0, 7 * 86_400, 98 * HOUR),
          ],
          state: None,
        },
        QuotaPool {
          description: None,
          id: "credits".into(),
          label: Some("Credits".into()),
          meters: vec![QuotaMeter {
            id: "balance".into(),
            label: Some("Balance".into()),
            remaining: Some(33_621.33),
            resets: None,
            unit: Some("credits".into()),
            used: None,
            window: None,
          }],
          state: Some(QuotaState::Available),
        },
      ],
      _ => Vec::new(),
    };

    if !pools.is_empty() {
      events.push(Event::QuotaUpdated {
        at: Timestamp::from(now - 4 * MINUTE),
        quota: Quota { pools },
        session,
      });
    }

    events.extend([
      Event::SessionEnded { id: session },
      Event::ThreadDeleted { id: thread },
    ]);
  }

  events
}

pub(crate) fn machine() -> Machine {
  Machine {
    cores: 12,
    cpu: 18.0,
    disk: Capacity {
      total: 2_000_000_000_000,
      used: 554_000_000_000,
    },
    host: "studio".into(),
    memory: Capacity {
      total: 64 << 30,
      used: 23 << 30,
    },
  }
}

fn message(text: &str) -> Vec<(u64, Beat)> {
  chunks(text, |text| AgentEvent::MessageChunk { text })
}

pub(crate) fn options(harness: &HarnessName) -> Vec<ConfigOption> {
  let models = match harness.to_string().as_str() {
    "codex" => [
      ("gpt-6.3-astra", "GPT-6.3-Astra"),
      ("gpt-6.2-sol", "GPT-6.2-Sol"),
      ("gpt-6.1-terra", "GPT-6.1 Terra"),
    ],
    _ => [
      ("opus", "Claude Opus 5.5"),
      ("sonnet", "Claude Sonnet 5.5"),
      ("haiku", "Claude Haiku 5.5"),
    ],
  };

  vec![
    config(("model", Category::Model, "Model"), models[0].0, &models),
    config(
      ("effort", Category::ThoughtLevel, "Reasoning"),
      "high",
      &[
        ("low", "Low"),
        ("medium", "Medium"),
        ("high", "High"),
        ("max", "Max"),
      ],
    ),
    config(
      ("mode", Category::Mode, "Mode"),
      "default",
      &[
        ("default", "Always ask"),
        ("acceptEdits", "Accept edits"),
        ("bypassPermissions", "Full access"),
      ],
    ),
  ]
}

fn plan(entries: &[(&str, PlanStatus)]) -> Vec<(u64, Beat)> {
  vec![(
    300,
    Beat::Update(AgentEvent::Plan {
      entries: entries
        .iter()
        .map(|(content, status)| PlanEntry {
          content: (*content).into(),
          status: *status,
        })
        .collect(),
    }),
  )]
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

pub(crate) fn pull_request() -> PullRequest {
  PullRequest {
    number: 128,
    status: Some(PullRequestStatus {
      checks: Checks {
        failing: 0,
        passing: 0,
        pending: 3,
      },
      review: Some(ReviewDecision::Required),
      state: PullRequestState::Open,
    }),
    title: "Add a sidebar shortcut".into(),
    url: "https://github.com/example/app/pull/128".into(),
  }
}

pub(crate) fn seed(stage: &mut Stage, now: i64) -> (ThreadId, Vec<RunId>) {
  let builtins = builtins();

  let harnesses = builtins
    .iter()
    .map(|harness| harness.name.clone())
    .collect::<Vec<HarnessName>>();

  for harness in &harnesses {
    stage.emit(
      Event::HarnessProbed {
        harness: harness.clone(),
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

  let (blog, blog_session) = thread(
    stage,
    site,
    "Migrate blog to markdown",
    &harnesses[0],
    now - 26 * HOUR,
  );

  let blog_run = finish(
    stage,
    blog_session,
    "Move the blog posts from HTML to markdown and keep the URLs.",
    [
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
    (now - 26 * HOUR + MINUTE, now - 25 * HOUR),
  );

  view(stage, blog, blog_run, now);

  stage.emit(Event::SessionEnded { id: blog_session }, now);

  stage.emit(Event::ThreadClosed { id: blog }, now);

  let (tidy, tidy_session) = thread(
    stage,
    mikage,
    "Tidy error types",
    &harnesses[0],
    now - 3 * HOUR - 10 * MINUTE,
  );

  let tidy_run = finish(
    stage,
    tidy_session,
    "Collapse the error variants that only wrap io::Error.",
    [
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
    (now - 3 * HOUR - 5 * MINUTE, now - 3 * HOUR - MINUTE),
  );

  view(stage, tidy, tidy_run, now);

  let (og, og_session) = thread(
    stage,
    site,
    "Fix og images on Safari",
    &harnesses[1],
    now - 2 * HOUR - 20 * MINUTE,
  );

  let og_run = finish(
    stage,
    og_session,
    "The og images render blank on Safari. Fix them.",
    [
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
    (now - 2 * HOUR - 15 * MINUTE, now - 2 * HOUR - 8 * MINUTE),
  );

  view(stage, og, og_run, now);

  let (sidebar, sidebar_session) = thread(
    stage,
    mikage,
    "Port sidebar to SplitView",
    &harnesses[0],
    now - 40 * MINUTE,
  );

  stage.emit(
    Event::UpstreamChanged {
      thread: sidebar,
      upstream: Some(Upstream {
        ahead: 2,
        behind: 0,
      }),
    },
    now - 40 * MINUTE,
  );

  let sidebar_run = finish(
    stage,
    sidebar_session,
    "Port the sidebar to SplitView and draw thread status with our own \
     glyphs.",
    [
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
    (now - 38 * MINUTE, now - 31 * MINUTE),
  );

  view(stage, sidebar, sidebar_run, now);

  let (_, notes_session) = thread(
    stage,
    mikage,
    "Write release notes",
    &harnesses[0],
    now - 55 * MINUTE + 30 * SECOND,
  );

  finish(
    stage,
    notes_session,
    "Write release notes for 0.1.",
    [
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
    (now - 52 * MINUTE, now - 47 * MINUTE),
  );

  let (_, reconnect_session) = thread(
    stage,
    mikage,
    "Fix flaky reconnect test",
    &harnesses[0],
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

pub(crate) fn setup(request: &str) -> VecDeque<(u64, Beat)> {
  let schedule = Example::ALL
    .into_iter()
    .find(|example| example.text() == request)
    .map_or_else(
      || Schedule::Cron {
        expression: "0 9 * * *".parse().unwrap(),
      },
      Example::schedule,
    );

  let task = request.split_once(", ").map_or(request, |(_, task)| task);

  let mut chars = task.chars();

  let title = chars.next().map_or_default(|first| {
    first.to_uppercase().chain(chars).collect::<String>()
  });

  let words = automations::words(&schedule, 0);

  [
    thought("I'll schedule this with create_automation."),
    tool(
      ToolKind::Other,
      "create_automation",
      Some(&format!("{title}: {words}")),
    ),
    vec![(
      200,
      Beat::Schedule {
        prompt: format!("{title}."),
        schedule,
        title: title.clone(),
      },
    )],
    message(&format!(
      "Done. “{title}” is scheduled: {words}, server time. Each run posts in \
       this thread. Pause, change or delete it from Scheduled."
    )),
  ]
  .concat()
  .into_iter()
  .chain([(300, Beat::Complete)])
  .collect()
}

fn start(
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

fn suggestion(project: &str, prompt: &str) -> &'static str {
  match (project, prompt.trim_end().ends_with('?')) {
    ("mikage", false) => "Show ⌘B in the sidebar button's tooltip too",
    ("mikage", true) => "What happens when the app reconnects?",
    _ => "Add a switch to pick light or dark by hand",
  }
}

fn summary(text: &str) -> Vec<(u64, Beat)> {
  vec![(0, Beat::Summary(text.into()))]
}

fn thought(text: &str) -> Vec<(u64, Beat)> {
  chunks(text, |text| AgentEvent::ThoughtChunk { text })
}

fn thread(
  stage: &mut Stage,
  project: ProjectId,
  title: &str,
  harness: &HarnessName,
  at: i64,
) -> (ThreadId, SessionId) {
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
      options: options(harness),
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

fn tool(kind: ToolKind, title: &str, output: Option<&str>) -> Vec<(u64, Beat)> {
  let detail = ToolDetail {
    content: output
      .map(|text| ToolContent::Text { text: text.into() })
      .into_iter()
      .collect(),
    ..ToolDetail::default()
  };

  let wait = if kind == ToolKind::Execute { 2200 } else { 600 };

  vec![
    (
      400,
      Beat::Update(AgentEvent::ToolCall {
        detail: ToolDetail {
          input: (kind == ToolKind::Execute).then(|| {
            json!({"command": title.trim_start_matches("Run ")}).to_string()
          }),
          kind,
          ..ToolDetail::default()
        },
        id: title.into(),
        status: ToolCallStatus::InProgress,
        title: title.into(),
      }),
    ),
    (
      wait,
      Beat::Update(AgentEvent::ToolCallUpdate {
        detail,
        id: title.into(),
        status: Some(ToolCallStatus::Completed),
        title: None,
      }),
    ),
  ]
}

pub(crate) fn title(project: &str, prompt: &str) -> &'static str {
  match (project, prompt.trim_end().ends_with('?')) {
    ("mikage", true) if prompt.contains("redb") => "Why the log uses redb",
    ("mikage", false) => "Sidebar toggle shortcut",
    ("mikage", true) => "Server events in the UI",
    _ => "Dark mode styles",
  }
}

pub(crate) fn turn(project: &str, prompt: &str) -> VecDeque<(u64, Beat)> {
  let beats = match (project, prompt.trim_end().ends_with('?')) {
    ("mikage", true) if prompt.contains("redb") => [
      tool(
        ToolKind::Read,
        "Read crates/mikage-storage/src/store.rs",
        None,
      ),
      message(
        "Because the log needs one transaction that covers events, their \
         effects and the receipt. redb gives that in a single file, with no \
         C library to build and no server to run.\n\nSQLite would work too. \
         It adds SQL that nothing here needs, since every read goes through \
         `State`.",
      ),
    ]
    .concat(),
    ("mikage", false) => [
      thought("Let me find where this is handled before I change anything."),
      tool(
        ToolKind::Search,
        "rg -n \"fn key\" crates/mikage-ui/src",
        None,
      ),
      tool(ToolKind::Read, "Read crates/mikage-ui/src/view.rs", None),
      plan(&[
        ("Find the handler", PlanStatus::Completed),
        ("Make the change", PlanStatus::InProgress),
        ("Run the UI tests", PlanStatus::Pending),
      ]),
      thought(
        "Key handling already goes through one match, so the new case \
         belongs there rather than in a separate listener.",
      ),
      edit(
        "crates/mikage-ui/src/view.rs",
        Some("    Key::Command('k') => s.toggle_palette(tx),"),
        "    Key::Command('k') => s.toggle_palette(tx),\n    \
         Key::Command('b') => s.toggle_sidebar(),",
      ),
      plan(&[
        ("Find the handler", PlanStatus::Completed),
        ("Make the change", PlanStatus::Completed),
        ("Run the UI tests", PlanStatus::InProgress),
      ]),
      vec![(400, Beat::Ask("Run cargo test -p mikage-ui".into()))],
      tool(
        ToolKind::Execute,
        "Run cargo test -p mikage-ui",
        Some("test result: ok. 64 passed; 0 failed"),
      ),
      plan(&[
        ("Find the handler", PlanStatus::Completed),
        ("Make the change", PlanStatus::Completed),
        ("Run the UI tests", PlanStatus::Completed),
      ]),
      summary("Added a ⌘B sidebar shortcut"),
      message(
        "Done. The change lives in `view.rs` next to the existing key \
         handling, so it goes through the same path as every other \
         shortcut.\n\n- Added the new case to `key`\n- Left focus \
         handling as it was\n\nThe UI tests pass.",
      ),
    ]
    .concat(),
    ("mikage", true) => [
      thought(
        "This is about how events flow from the server into the UI state.",
      ),
      tool(ToolKind::Read, "Read crates/mikage-ui/src/state.rs", None),
      tool(ToolKind::Search, "rg \"fn receive\" crates/mikage-ui", None),
      message(
        "Every change arrives as an event. `State::receive` applies it \
         to the model, and the view reads from the model on the next \
         frame:\n\n```rust\nMessage::Notification(Notification::Event(\
         record)) => {\n  self.record(&record, now);\n  \
         self.model.apply(&record.event)?;\n}\n```\n\nStreaming text \
         goes through `Notification::Update` instead, so a long turn \
         never rewrites the log.",
      ),
    ]
    .concat(),
    _ => [
      thought("Let me check how the layout loads styles first."),
      tool(ToolKind::Read, "Read src/layouts/Base.astro", None),
      edit(
        "src/styles/global.css",
        Some(":root {\n  --ink: #111;\n  --paper: #fff;\n}"),
        ":root {\n  --ink: #111;\n  --paper: #fff;\n}\n\n@media \
         (prefers-color-scheme: dark) {\n  :root {\n    --ink: #eee;\n    \
         --paper: #111;\n  }\n}",
      ),
      tool(
        ToolKind::Execute,
        "Run npm run build",
        Some("24 page(s) built in 1.88s"),
      ),
      summary("Added a dark color scheme"),
      message(
        "Done. The styles read from two custom properties now, so the \
         change is one media query in `global.css`. The build passes.",
      ),
    ]
    .concat(),
  };

  let suggestion = suggestion(project, prompt).into();

  beats
    .into_iter()
    .chain([
      (300, Beat::Complete),
      (SUGGESTION_DELAY, Beat::Suggest(suggestion)),
    ])
    .collect()
}

fn view(stage: &mut Stage, thread: ThreadId, run: RunId, at: i64) {
  stage.emit(Event::ThreadViewed { run, thread }, at);
}

pub(crate) fn worktree(title: &str) -> Utf8PathBuf {
  format!(
    "~/.mikage/worktrees/{}",
    title.to_lowercase().replace(' ', "-")
  )
  .into()
}

pub(crate) fn builtins() -> Vec<HarnessInfo> {
  [("claude-code", "Claude"), ("codex", "Codex"), ("pi", "Pi")]
    .map(|(name, label)| HarnessInfo {
      builtin: true,
      label: label.into(),
      program: name.into(),
      ..HarnessInfo::local(name.parse().unwrap())
    })
    .into()
}
