use super::*;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct StepGroup {
  pub(crate) actions: Vec<String>,
  pub(crate) note: Option<String>,
}

impl StepGroup {
  const ACTION_LEN: usize = 120;

  fn action(detail: &ToolDetail, title: &str, root: &Utf8Path) -> String {
    let title = title.split_whitespace().collect::<Vec<&str>>().join(" ");

    let verb = match detail.kind {
      ToolKind::Delete => Some(("delete", "deleted")),
      ToolKind::Edit => Some(("edit", "edited")),
      ToolKind::Execute => Some(("run", "ran")),
      ToolKind::Fetch => Some(("fetch", "fetched")),
      ToolKind::Move => Some(("move", "moved")),
      ToolKind::Other | ToolKind::Think => None,
      ToolKind::Read => Some(("read", "read")),
      ToolKind::Search => Some(("search", "searched")),
    };

    let first = title
      .split_whitespace()
      .next()
      .unwrap_or_default()
      .to_lowercase();

    let action = match verb {
      Some((present, past)) if first != present && first != past => {
        format!("{past} {title}")
      }
      Some(_) | None => title.clone(),
    };

    let paths = match detail.kind {
      ToolKind::Delete | ToolKind::Edit | ToolKind::Move => detail
        .content
        .iter()
        .filter_map(|content| match content {
          ToolContent::Diff { path, .. } => Some(path),
          ToolContent::Terminal { .. } | ToolContent::Text { .. } => None,
        })
        .collect::<Vec<&Utf8PathBuf>>(),
      ToolKind::Read => detail.locations.iter().collect(),
      ToolKind::Execute
      | ToolKind::Fetch
      | ToolKind::Other
      | ToolKind::Search
      | ToolKind::Think => Vec::new(),
    }
    .into_iter()
    .map(|path| path.strip_prefix(root).unwrap_or(path).as_str())
    .filter(|path| !title.contains(path))
    .collect::<BTreeSet<&str>>();

    let action = if paths.is_empty() {
      action
    } else {
      format!(
        "{action} ({})",
        paths.into_iter().collect::<Vec<&str>>().join(", "),
      )
    };

    if action.chars().count() <= Self::ACTION_LEN {
      return action;
    }

    action
      .chars()
      .take(Self::ACTION_LEN - 1)
      .chain(['…'])
      .collect()
  }

  pub(crate) fn new(
    items: &[Item],
    group: Range<usize>,
    root: &Utf8Path,
  ) -> Self {
    Self {
      actions: items[group.clone()]
        .iter()
        .filter_map(|item| match item {
          Item::ToolCall { detail, title, .. } => {
            Some(Self::action(detail, title, root))
          }
          Item::Compaction { .. }
          | Item::Message { .. }
          | Item::Plan { .. }
          | Item::Retry(_)
          | Item::Thought { .. } => None,
        })
        .collect(),
      note: items[..group.start]
        .iter()
        .rev()
        .find_map(|item| match item {
          Item::Message { text } => Some(text.trim().into()),
          Item::Compaction { .. }
          | Item::Plan { .. }
          | Item::Retry(_)
          | Item::Thought { .. }
          | Item::ToolCall { .. } => None,
        }),
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, mikage_protocol::ToolCallStatus};

  fn tool(kind: ToolKind, title: &str, paths: &[&str]) -> Item {
    let paths = paths.iter().map(Utf8PathBuf::from);

    Item::ToolCall {
      detail: ToolDetail {
        content: paths
          .clone()
          .map(|path| ToolContent::Diff {
            new: "foo".into(),
            old: None,
            path,
          })
          .collect(),
        kind,
        locations: paths.collect(),
        ..ToolDetail::default()
      },
      id: "foo".into(),
      status: ToolCallStatus::Completed,
      title: title.into(),
    }
  }

  #[test]
  fn action() {
    #[track_caller]
    fn case(kind: ToolKind, title: &str, paths: &[&str], expected: &str) {
      assert_eq!(
        StepGroup::new(
          &[tool(kind, title, paths)],
          0..1,
          Utf8Path::new("/foo")
        )
        .actions,
        [expected],
      );
    }

    case(ToolKind::Read, "Read bar", &["/foo/bar"], "Read bar");
    case(ToolKind::Read, "View", &["/foo/bar"], "read View (bar)");
    case(
      ToolKind::Edit,
      "Edit",
      &["/foo/bar", "/baz"],
      "Edit (/baz, bar)",
    );
    case(
      ToolKind::Execute,
      "cargo  test\n-p foo",
      &[],
      "ran cargo test -p foo",
    );
    case(ToolKind::Execute, "Run cargo test", &[], "Run cargo test");
    case(ToolKind::Search, "rg foo", &["/foo/bar"], "searched rg foo");
    case(ToolKind::Other, "foo", &[], "foo");
    case(
      ToolKind::Other,
      &"a".repeat(StepGroup::ACTION_LEN + 1),
      &[],
      &format!("{}…", "a".repeat(119)),
    );
    case(
      ToolKind::Other,
      &"a".repeat(StepGroup::ACTION_LEN),
      &[],
      &"a".repeat(120),
    );
  }

  #[test]
  fn new() {
    assert_eq!(
      StepGroup::new(
        &[
          Item::Message { text: "foo".into() },
          Item::Thought { text: "bar".into() },
          tool(ToolKind::Other, "baz", &[]),
          Item::Plan {
            entries: Vec::new(),
          },
          Item::Message {
            text: " qux ".into()
          },
          Item::Plan {
            entries: Vec::new(),
          },
          tool(ToolKind::Other, "quux", &[]),
          tool(ToolKind::Other, "corge", &[]),
        ],
        6..8,
        Utf8Path::new("/foo"),
      ),
      StepGroup {
        actions: vec!["quux".into(), "corge".into()],
        note: Some("qux".into()),
      },
    );

    assert_eq!(
      StepGroup::new(
        &[tool(ToolKind::Other, "foo", &[])],
        0..1,
        Utf8Path::new("/")
      )
      .note,
      None,
    );
  }
}
