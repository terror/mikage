use super::*;

const SUGGESTION_DELAY: u64 = 900;

pub(crate) struct Topic {
  beats: fn() -> Vec<(u64, Beat)>,
  suggestion: &'static str,
  pub(crate) title: &'static str,
}

impl Topic {
  const DARK_MODE: Self = Self {
    beats: dark_mode,
    suggestion: "Add a switch to pick light or dark by hand",
    title: "Dark mode styles",
  };

  const EVENTS: Self = Self {
    beats: events,
    suggestion: "What happens when the app reconnects?",
    title: "Server events in the UI",
  };

  const SHORTCUT: Self = Self {
    beats: shortcut,
    suggestion: "Show ⌘B in the sidebar button's tooltip too",
    title: "Sidebar toggle shortcut",
  };

  const STORAGE: Self = Self {
    beats: storage,
    suggestion: "What happens when the app reconnects?",
    title: "Why the log uses redb",
  };

  pub(crate) fn of(project: &str, prompt: &str) -> Self {
    match (project, prompt.trim_end().ends_with('?')) {
      ("mikage", true) if prompt.contains("redb") => Self::STORAGE,
      ("mikage", false) => Self::SHORTCUT,
      ("mikage", true) => Self::EVENTS,
      _ => Self::DARK_MODE,
    }
  }

  pub(crate) fn turn(&self) -> VecDeque<(u64, Beat)> {
    (self.beats)()
      .into_iter()
      .chain([
        (300, Beat::Complete),
        (SUGGESTION_DELAY, Beat::Suggest(self.suggestion.into())),
      ])
      .collect()
  }
}

fn dark_mode() -> Vec<(u64, Beat)> {
  [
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
  .concat()
}

fn events() -> Vec<(u64, Beat)> {
  [
    thought("This is about how events flow from the server into the UI state."),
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
  .concat()
}

fn shortcut() -> Vec<(u64, Beat)> {
  [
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
  .concat()
}

fn storage() -> Vec<(u64, Beat)> {
  [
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
  .concat()
}
