use super::*;

fn path(args: &Value) -> Option<&str> {
  args
    .get("path")
    .or_else(|| args.get("file_path"))
    .and_then(Value::as_str)
}

pub(crate) fn started(tool: String, name: &str, args: &Value) -> AgentEvent {
  let command = args.get("command").and_then(Value::as_str);

  let kind = match name {
    "bash" => ToolKind::Execute,
    "edit" | "write" => ToolKind::Edit,
    "find" | "grep" | "ls" => ToolKind::Search,
    "read" => ToolKind::Read,
    _ if command.is_some() => ToolKind::Execute,
    _ => ToolKind::Other,
  };

  let title = match (command, path(args)) {
    (Some(command), _) => command.lines().next().unwrap_or_default().into(),
    (None, Some(path)) => format!("{name} {path}"),
    (None, None) => name.into(),
  };

  AgentEvent::ToolCall {
    detail: ToolDetail {
      content: Vec::new(),
      input: Some(args.to_string()),
      kind,
      locations: path(args).map(Utf8PathBuf::from).into_iter().collect(),
    },
    id: tool,
    status: ToolCallStatus::InProgress,
    title,
  }
}

pub(crate) fn ended(
  tool: String,
  error: bool,
  result: ToolResult,
) -> AgentEvent {
  let text = result
    .content
    .into_iter()
    .filter_map(|content| match content {
      Content::Text { text } => Some(text),
      Content::Unknown => None,
    })
    .collect::<Vec<String>>()
    .join("\n");

  AgentEvent::ToolCallUpdate {
    detail: ToolDetail {
      content: if text.is_empty() {
        Vec::new()
      } else {
        vec![ToolContent::Text { text }]
      },
      ..ToolDetail::default()
    },
    id: tool,
    status: Some(if error {
      ToolCallStatus::Failed
    } else {
      ToolCallStatus::Completed
    }),
    title: None,
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn started() {
    #[track_caller]
    fn case(name: &str, args: &Value, kind: ToolKind, title: &str) {
      let AgentEvent::ToolCall {
        detail,
        title: actual,
        ..
      } = super::started("foo".into(), name, args)
      else {
        panic!("expected tool call");
      };

      assert_eq!((detail.kind, actual.as_str()), (kind, title));
    }

    case(
      "bash",
      &json!({"command": "foo\nbar"}),
      ToolKind::Execute,
      "foo",
    );
    case("read", &json!({"path": "foo"}), ToolKind::Read, "read foo");
    case(
      "write",
      &json!({"path": "foo"}),
      ToolKind::Edit,
      "write foo",
    );
    case("grep", &json!({"pattern": "foo"}), ToolKind::Search, "grep");
    case(
      "foo",
      &json!({"command": "cd bar; baz"}),
      ToolKind::Execute,
      "cd bar; baz",
    );
    case(
      "mcp__mikage__foo",
      &json!({}),
      ToolKind::Other,
      "mcp__mikage__foo",
    );
  }
}
