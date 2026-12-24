use super::*;

const CHUNK: usize = 3;

const PACE: u64 = 45;

fn chunks(text: &str, event: fn(String) -> AgentEvent) -> Vec<(u64, Beat)> {
  text
    .split_inclusive(' ')
    .collect::<Vec<&str>>()
    .chunks(CHUNK)
    .map(|words| (PACE, Beat::Update(event(words.concat()))))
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

pub(super) fn edit(
  path: &str,
  old: Option<&str>,
  new: &str,
) -> Vec<(u64, Beat)> {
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

pub(super) fn message(text: &str) -> Vec<(u64, Beat)> {
  chunks(text, |text| AgentEvent::MessageChunk { text })
}

pub(super) fn plan(entries: &[(&str, PlanStatus)]) -> Vec<(u64, Beat)> {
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

pub(super) fn summary(text: &str) -> Vec<(u64, Beat)> {
  vec![(0, Beat::Summary(text.into()))]
}

pub(super) fn thought(text: &str) -> Vec<(u64, Beat)> {
  chunks(text, |text| AgentEvent::ThoughtChunk { text })
}

pub(super) fn tool(
  kind: ToolKind,
  title: &str,
  output: Option<&str>,
) -> Vec<(u64, Beat)> {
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
