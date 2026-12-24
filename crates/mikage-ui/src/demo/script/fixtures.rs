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

pub(crate) const REJECT: &str = "reject";

pub(crate) const REMOTE: &str = "origin";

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

pub(crate) fn worktree(title: &str) -> Utf8PathBuf {
  format!(
    "~/.mikage/worktrees/{}",
    title.to_lowercase().replace(' ', "-")
  )
  .into()
}
