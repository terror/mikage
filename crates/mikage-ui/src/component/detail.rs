use super::*;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Detail {
  Command {
    command: String,
    exit: Option<i64>,
    output: String,
  },
  Input {
    input: String,
    output: String,
  },
  Output {
    output: String,
  },
  Target {
    output: String,
    target: String,
  },
}

impl Detail {
  pub(crate) fn command(input: Option<&Value>, title: &str) -> String {
    match input.and_then(|input| input.get("command")) {
      Some(Value::String(command)) => command.clone(),
      Some(Value::Array(words)) => {
        let words = words
          .iter()
          .filter_map(Value::as_str)
          .collect::<Vec<&str>>();

        match words.as_slice() {
          [_, "-c" | "-lc", script] => (*script).to_owned(),
          _ => words.join(" "),
        }
      }
      _ => title.trim().trim_matches('`').to_owned(),
    }
  }

  fn exit(output: &str) -> Option<i64> {
    output.lines().find_map(|line| {
      let line = line.trim().to_lowercase();

      let rest = line
        .strip_prefix("exit code")
        .or_else(|| line.strip_prefix("exit status"))
        .or_else(|| {
          line.split_once("exited with code").map(|(_, rest)| rest)
        })?;

      rest
        .trim_start_matches([':', ' '])
        .split(|c: char| !c.is_ascii_digit() && c != '-')
        .next()?
        .parse()
        .ok()
    })
  }

  pub(crate) fn new(
    kind: WorkKind,
    status: ToolCallStatus,
    title: &str,
    detail: &ToolDetail,
  ) -> Self {
    let value = detail
      .input
      .as_deref()
      .and_then(|input| serde_json::from_str::<Value>(input).ok());

    let output = detail
      .content
      .iter()
      .filter_map(|content| match content {
        ToolContent::Text { text } => Some(Self::unfence(text)),
        ToolContent::Diff { .. } | ToolContent::Terminal { .. } => None,
      })
      .collect::<Vec<&str>>()
      .join("\n");

    if kind == WorkKind::Run {
      return Self::Command {
        command: Self::command(value.as_ref(), title),
        exit: if status == ToolCallStatus::Failed {
          Self::exit(&output)
        } else {
          None
        },
        output,
      };
    }

    let input = value
      .as_ref()
      .map(Value::to_string)
      .or_else(|| detail.input.clone());

    let target = Self::target(kind, value.as_ref())
      .or_else(|| detail.locations.first().map(ToString::to_string));

    match (kind, target, input) {
      (WorkKind::Other, _, Some(input)) | (_, None, Some(input)) => {
        Self::Input { input, output }
      }
      (_, Some(target), _) => Self::Target { output, target },
      (_, None, None) => Self::Output { output },
    }
  }

  pub(crate) fn shown(detail: &ToolDetail) -> bool {
    detail.input.is_some()
      || !detail.locations.is_empty()
      || detail
        .content
        .iter()
        .any(|content| matches!(content, ToolContent::Text { .. }))
  }

  fn target(kind: WorkKind, input: Option<&Value>) -> Option<String> {
    let field = |names: &[&str]| {
      names
        .iter()
        .find_map(|name| input?.get(*name)?.as_str())
        .map(str::to_owned)
    };

    let path = field(&["file_path", "path", "filePath", "notebook_path"]);

    match kind {
      WorkKind::Fetch => field(&["url", "query"]),
      WorkKind::Read => {
        let path = path?;

        let number = |name: &str| input?.get(name)?.as_u64();

        Some(match (number("offset"), number("limit")) {
          (Some(offset), Some(limit)) if limit > 1 => {
            format!("{path}:{offset}-{}", offset + limit - 1)
          }
          (Some(offset), _) => format!("{path}:{offset}"),
          (None, _) => path,
        })
      }
      WorkKind::Search => match (field(&["pattern", "query"]), path) {
        (Some(pattern), Some(path)) => Some(format!("{pattern} in {path}")),
        (Some(pattern), None) => Some(pattern),
        (None, path) => path,
      },
      WorkKind::Edit | WorkKind::Other | WorkKind::Run => path,
    }
  }

  fn unfence(text: &str) -> &str {
    let text = text.trim_end();

    let Some((open, body)) = text.split_once('\n') else {
      return text;
    };

    let ticks = open.len() - open.trim_start_matches('`').len();

    if ticks < 3 {
      return text;
    }

    let fence = &open[..ticks];

    match body.rsplit_once('\n') {
      Some((inner, close)) if close.trim() == fence => inner,
      None if body.trim() == fence => "",
      _ => text,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new() {
    #[track_caller]
    fn case(
      kind: ToolKind,
      status: ToolCallStatus,
      input: Option<&str>,
      output: Option<&str>,
      expected: &Detail,
    ) {
      assert_eq!(
        Detail::new(
          WorkKind::of(kind, ""),
          status,
          "`foo`",
          &ToolDetail {
            content: output
              .map(|text| ToolContent::Text { text: text.into() })
              .into_iter()
              .collect(),
            input: input.map(Into::into),
            kind,
            locations: vec!["/bar".into()],
          },
        ),
        *expected,
      );
    }

    let command =
      |command: &str, exit: Option<i64>, output: &str| Detail::Command {
        command: command.into(),
        exit,
        output: output.into(),
      };

    let target = |target: &str, output: &str| Detail::Target {
      output: output.into(),
      target: target.into(),
    };

    case(
      ToolKind::Execute,
      ToolCallStatus::Failed,
      Some(r#"{"command":["bash","-lc","foo"]}"#),
      Some("bar\nCommand exited with code 1"),
      &command("foo", Some(1), "bar\nCommand exited with code 1"),
    );
    case(
      ToolKind::Execute,
      ToolCallStatus::Failed,
      Some(r#"{"command":["foo","bar"]}"#),
      Some("Exit code: -2"),
      &command("foo bar", Some(-2), "Exit code: -2"),
    );
    case(
      ToolKind::Execute,
      ToolCallStatus::Failed,
      None,
      Some("````console\nexit status 3\n````"),
      &command("foo", Some(3), "exit status 3"),
    );
    case(
      ToolKind::Execute,
      ToolCallStatus::Failed,
      None,
      Some("```\n```"),
      &command("foo", None, ""),
    );
    case(
      ToolKind::Execute,
      ToolCallStatus::Completed,
      None,
      Some("```\nExit code 2\n``"),
      &command("foo", None, "```\nExit code 2\n``"),
    );
    case(
      ToolKind::Read,
      ToolCallStatus::Completed,
      Some(r#"{"limit":1,"offset":3,"path":"foo"}"#),
      Some("``bar\nbaz"),
      &target("foo:3", "``bar\nbaz"),
    );
    case(
      ToolKind::Read,
      ToolCallStatus::Completed,
      Some(r#"{"file_path":"foo"}"#),
      None,
      &target("foo", ""),
    );
    case(
      ToolKind::Search,
      ToolCallStatus::Completed,
      Some(r#"{"query":"foo"}"#),
      None,
      &target("foo", ""),
    );
    case(
      ToolKind::Search,
      ToolCallStatus::Completed,
      Some(r#"{"path":"foo"}"#),
      None,
      &target("foo", ""),
    );
    case(
      ToolKind::Fetch,
      ToolCallStatus::Completed,
      Some(r#"{"query":"foo"}"#),
      None,
      &target("foo", ""),
    );
    case(
      ToolKind::Edit,
      ToolCallStatus::Completed,
      Some("foo"),
      None,
      &target("/bar", ""),
    );
    case(
      ToolKind::Fetch,
      ToolCallStatus::Completed,
      Some(r#"{"foo":1}"#),
      None,
      &target("/bar", ""),
    );
    case(
      ToolKind::Other,
      ToolCallStatus::Completed,
      Some("foo"),
      None,
      &Detail::Input {
        input: "foo".into(),
        output: String::new(),
      },
    );
    case(
      ToolKind::Other,
      ToolCallStatus::Completed,
      None,
      None,
      &target("/bar", ""),
    );
  }

  #[test]
  fn shown() {
    #[track_caller]
    fn case(detail: &ToolDetail, expected: bool) {
      assert_eq!(Detail::shown(detail), expected);
    }

    case(&ToolDetail::default(), false);
    case(
      &ToolDetail {
        content: vec![ToolContent::Terminal { id: "foo".into() }],
        ..ToolDetail::default()
      },
      false,
    );
    case(
      &ToolDetail {
        content: vec![ToolContent::Text { text: "foo".into() }],
        ..ToolDetail::default()
      },
      true,
    );
    case(
      &ToolDetail {
        input: Some("foo".into()),
        ..ToolDetail::default()
      },
      true,
    );
    case(
      &ToolDetail {
        locations: vec!["/foo".into()],
        ..ToolDetail::default()
      },
      true,
    );
  }
}
