use super::*;

pub trait Normalize<T> {
  fn normalize(self) -> T;
}

fn kind(kind: Option<v1::ToolKind>, input: Option<&Value>) -> ToolKind {
  match kind.map_or(ToolKind::Other, Normalize::normalize) {
    ToolKind::Other
      if input
        .and_then(|input| input.get("command"))
        .is_some_and(Value::is_string) =>
    {
      ToolKind::Execute
    }
    kind => kind,
  }
}

fn window(window: &str) -> Option<u64> {
  let (date, time) = window
    .strip_prefix('P')?
    .split_once('T')
    .unwrap_or((window.strip_prefix('P')?, ""));

  let mut seconds = 0u64;

  for (part, units) in [
    (date, &[('W', 7 * 24 * 60 * 60), ('D', 24 * 60 * 60)][..]),
    (time, &[('H', 60 * 60), ('M', 60), ('S', 1)][..]),
  ] {
    let mut rest = part;

    for (unit, size) in units {
      if let Some((count, tail)) = rest.split_once(*unit) {
        seconds = seconds
          .checked_add(count.parse::<u64>().ok()?.checked_mul(*size)?)?;
        rest = tail;
      }
    }

    if !rest.is_empty() {
      return None;
    }
  }

  Some(seconds)
}

impl Normalize<Option<AgentEvent>> for v1::SessionUpdate {
  fn normalize(self) -> Option<AgentEvent> {
    match self {
      Self::AgentMessageChunk(v1::ContentChunk {
        content: v1::ContentBlock::Text(content),
        ..
      }) => Some(AgentEvent::MessageChunk { text: content.text }),
      Self::AgentThoughtChunk(v1::ContentChunk {
        content: v1::ContentBlock::Text(content),
        ..
      }) => Some(AgentEvent::ThoughtChunk { text: content.text }),
      Self::Plan(plan) => Some(AgentEvent::Plan {
        entries: plan
          .entries
          .into_iter()
          .map(|entry| PlanEntry {
            content: entry.content,
            status: entry.status.normalize(),
          })
          .collect(),
      }),
      Self::ToolCall(tool_call) => Some(AgentEvent::ToolCall {
        detail: ToolDetail {
          content: tool_call.content.normalize(),
          input: tool_call.raw_input.as_ref().map(ToString::to_string),
          kind: kind(Some(tool_call.kind), tool_call.raw_input.as_ref()),
          locations: tool_call.locations.normalize(),
        },
        id: tool_call.tool_call_id.0.to_string(),
        status: tool_call.status.normalize(),
        title: tool_call.title,
      }),
      Self::ToolCallUpdate(update) => Some(AgentEvent::ToolCallUpdate {
        detail: update.fields.clone().normalize(),
        id: update.tool_call_id.0.to_string(),
        status: update.fields.status.map(Normalize::normalize),
        title: update.fields.title,
      }),
      _ => None,
    }
  }
}

impl Normalize<ApprovalOption> for v1::PermissionOption {
  fn normalize(self) -> ApprovalOption {
    ApprovalOption {
      id: self.option_id.0.to_string(),
      kind: self.kind.normalize(),
      name: self.name,
    }
  }
}

impl Normalize<ApprovalOptionKind> for v1::PermissionOptionKind {
  fn normalize(self) -> ApprovalOptionKind {
    match self {
      Self::AllowAlways => ApprovalOptionKind::AllowAlways,
      Self::AllowOnce => ApprovalOptionKind::AllowOnce,
      Self::RejectAlways => ApprovalOptionKind::RejectAlways,
      Self::RejectOnce => ApprovalOptionKind::RejectOnce,
      _ => ApprovalOptionKind::Other,
    }
  }
}

impl Normalize<PlanStatus> for v1::PlanEntryStatus {
  fn normalize(self) -> PlanStatus {
    match self {
      Self::Completed => PlanStatus::Completed,
      Self::InProgress => PlanStatus::InProgress,
      _ => PlanStatus::Pending,
    }
  }
}

impl Normalize<ConfigOption> for v1::SessionModeState {
  fn normalize(self) -> ConfigOption {
    ConfigOption {
      category: Some(Category::Mode),
      current: self.current_mode_id.0.to_string(),
      id: "mode".into(),
      name: "Mode".into(),
      values: self
        .available_modes
        .into_iter()
        .map(|mode| ConfigValue {
          name: mode.name,
          value: mode.id.0.to_string(),
        })
        .collect(),
    }
  }
}

impl Normalize<Quota> for v1::QuotaStatusUpdateNotification {
  fn normalize(self) -> Quota {
    Quota {
      pools: self
        .pools
        .into_iter()
        .map(|pool| QuotaPool {
          description: pool.description,
          id: pool.pool_id.to_string(),
          label: pool.label,
          meters: pool
            .meters
            .into_iter()
            .map(|meter| QuotaMeter {
              id: meter.meter_id.to_string(),
              label: meter.label,
              remaining: meter.remaining,
              resets: meter
                .resets_at
                .and_then(|resets| resets.parse::<Timestamp>().ok()),
              unit: meter.unit,
              used: meter.used_percent,
              window: meter.window.as_deref().and_then(window),
            })
            .collect(),
          state: pool.state.and_then(|state| match state {
            v1::QuotaPoolState::Available => Some(QuotaState::Available),
            v1::QuotaPoolState::Exhausted => Some(QuotaState::Exhausted),
            v1::QuotaPoolState::Unavailable => Some(QuotaState::Unavailable),
            _ => None,
          }),
        })
        .collect(),
    }
  }
}

impl Normalize<StopReason> for v1::StopReason {
  fn normalize(self) -> StopReason {
    match self {
      Self::Cancelled => StopReason::Cancelled,
      Self::EndTurn => StopReason::EndTurn,
      Self::MaxTokens => StopReason::MaxTokens,
      Self::MaxTurnRequests => StopReason::MaxTurnRequests,
      Self::Refusal => StopReason::Refusal,
      _ => StopReason::Other,
    }
  }
}

impl Normalize<Vec<SlashCommand>> for Vec<v1::AvailableCommand> {
  fn normalize(self) -> Vec<SlashCommand> {
    self
      .into_iter()
      .map(|command| SlashCommand {
        description: command.description,
        hint: match command.input {
          Some(v1::AvailableCommandInput::Unstructured(input)) => {
            Some(input.hint)
          }
          _ => None,
        },
        name: command.name,
      })
      .collect()
  }
}

impl Normalize<Vec<ConfigOption>> for Vec<v1::SessionConfigOption> {
  fn normalize(self) -> Vec<ConfigOption> {
    self
      .into_iter()
      .filter_map(|option| {
        let v1::SessionConfigKind::Select(select) = option.kind else {
          return None;
        };

        let values = match select.options {
          v1::SessionConfigSelectOptions::Grouped(groups) => {
            groups.into_iter().flat_map(|group| group.options).collect()
          }
          v1::SessionConfigSelectOptions::Ungrouped(options) => options,
          _ => Vec::new(),
        };

        Some(ConfigOption {
          category: option.category.map(|category| match category {
            v1::SessionConfigOptionCategory::Mode => Category::Mode,
            v1::SessionConfigOptionCategory::Model => Category::Model,
            v1::SessionConfigOptionCategory::ModelConfig => {
              Category::ModelConfig
            }
            v1::SessionConfigOptionCategory::Speed => Category::Speed,
            v1::SessionConfigOptionCategory::ThoughtLevel => {
              Category::ThoughtLevel
            }
            v1::SessionConfigOptionCategory::Other(other) => {
              Category::Unknown(other)
            }
            _ => Category::Unknown("other".into()),
          }),
          current: select.current_value.0.to_string(),
          id: option.id.0.to_string(),
          name: option.name,
          values: values
            .into_iter()
            .map(|value| ConfigValue {
              name: value.name,
              value: value.value.0.to_string(),
            })
            .collect(),
        })
      })
      .collect()
  }
}

impl Normalize<Vec<ToolContent>> for Vec<v1::ToolCallContent> {
  fn normalize(self) -> Vec<ToolContent> {
    self
      .into_iter()
      .filter_map(|content| match content {
        v1::ToolCallContent::Content(v1::Content {
          content: v1::ContentBlock::Text(text),
          ..
        }) => Some(ToolContent::Text { text: text.text }),
        v1::ToolCallContent::Diff(diff) => Some(ToolContent::Diff {
          new: diff.new_text,
          old: diff.old_text,
          path: Utf8PathBuf::from_path_buf(diff.path).ok()?,
        }),
        v1::ToolCallContent::Terminal(terminal) => {
          Some(ToolContent::Terminal {
            id: terminal.terminal_id.0.to_string(),
          })
        }
        _ => None,
      })
      .collect()
  }
}

impl Normalize<Vec<Utf8PathBuf>> for Vec<v1::ToolCallLocation> {
  fn normalize(self) -> Vec<Utf8PathBuf> {
    self
      .into_iter()
      .filter_map(|location| Utf8PathBuf::from_path_buf(location.path).ok())
      .collect()
  }
}

impl Normalize<ToolCallStatus> for v1::ToolCallStatus {
  fn normalize(self) -> ToolCallStatus {
    match self {
      Self::Completed => ToolCallStatus::Completed,
      Self::Failed => ToolCallStatus::Failed,
      Self::InProgress => ToolCallStatus::InProgress,
      _ => ToolCallStatus::Pending,
    }
  }
}

impl Normalize<ToolDetail> for v1::ToolCallUpdateFields {
  fn normalize(self) -> ToolDetail {
    ToolDetail {
      content: self.content.unwrap_or_default().normalize(),
      input: self.raw_input.as_ref().map(ToString::to_string),
      kind: kind(self.kind, self.raw_input.as_ref()),
      locations: self.locations.unwrap_or_default().normalize(),
    }
  }
}

impl Normalize<ToolKind> for v1::ToolKind {
  fn normalize(self) -> ToolKind {
    match self {
      Self::Delete => ToolKind::Delete,
      Self::Edit => ToolKind::Edit,
      Self::Execute => ToolKind::Execute,
      Self::Fetch => ToolKind::Fetch,
      Self::Move => ToolKind::Move,
      Self::Read => ToolKind::Read,
      Self::Search => ToolKind::Search,
      Self::Think => ToolKind::Think,
      _ => ToolKind::Other,
    }
  }
}

#[cfg(test)]
mod tests {
  use {super::*, serde_json::json};

  #[test]
  fn commands() {
    assert_eq!(
      Normalize::<Vec<SlashCommand>>::normalize(
        serde_json::from_str::<Vec<v1::AvailableCommand>>(
          r#"[{"name":"foo","description":"bar","input":{"hint":"baz"}},{"name":"qux","description":"quux"}]"#,
        )
        .unwrap(),
      ),
      [
        SlashCommand {
          description: "bar".into(),
          hint: Some("baz".into()),
          name: "foo".into(),
        },
        SlashCommand {
          description: "quux".into(),
          hint: None,
          name: "qux".into(),
        },
      ],
    );
  }

  #[test]
  fn tool_call_fields() {
    assert_eq!(
      serde_json::from_str::<v1::ToolCallUpdateFields>(
        r#"{"title":"foo","rawInput":{"command":"bar"},"locations":[{"path":"/baz"}]}"#,
      )
      .unwrap()
      .normalize(),
      ToolDetail {
        content: Vec::new(),
        input: Some(r#"{"command":"bar"}"#.into()),
        kind: ToolKind::Execute,
        locations: vec!["/baz".into()],
      },
    );
  }

  #[test]
  fn quota() {
    assert_eq!(
      serde_json::from_value::<v1::QuotaStatusUpdateNotification>(json!({
        "pools": [
          {
            "poolId": "foo",
            "label": "Foo",
            "state": "available",
            "meters": [
              {
                "meterId": "bar",
                "label": "Bar",
                "usedPercent": 12.5,
                "window": "PT5H",
                "resetsAt": "2026-12-25T19:00:00.000Z",
              },
              {
                "meterId": "baz",
                "unit": "credits",
                "remaining": 3.5,
                "window": "P1W2DT3M4S",
                "resetsAt": "qux",
              },
              { "meterId": 1 },
            ],
          },
          {
            "poolId": "qux",
            "description": "Quux",
            "state": "unavailable",
            "meters": [],
          },
          { "poolId": "waldo", "state": "exhausted", "meters": [] },
          { "poolId": "corge", "state": "grault", "meters": [{ "meterId": "garply", "window": "P1Y" }] },
          { "label": "waldo" },
        ],
      }))
      .unwrap()
      .normalize(),
      Quota {
        pools: vec![
          QuotaPool {
            description: None,
            id: "foo".into(),
            label: Some("Foo".into()),
            meters: vec![
              QuotaMeter {
                id: "bar".into(),
                label: Some("Bar".into()),
                remaining: None,
                resets: Some(Timestamp::from(1_798_225_200_000)),
                unit: None,
                used: Some(12.5),
                window: Some(5 * 60 * 60),
              },
              QuotaMeter {
                id: "baz".into(),
                label: None,
                remaining: Some(3.5),
                resets: None,
                unit: Some("credits".into()),
                used: None,
                window: Some(9 * 24 * 60 * 60 + 3 * 60 + 4),
              },
            ],
            state: Some(QuotaState::Available),
          },
          QuotaPool {
            description: Some("Quux".into()),
            id: "qux".into(),
            label: None,
            meters: Vec::new(),
            state: Some(QuotaState::Unavailable),
          },
          QuotaPool {
            description: None,
            id: "waldo".into(),
            label: None,
            meters: Vec::new(),
            state: Some(QuotaState::Exhausted),
          },
          QuotaPool {
            description: None,
            id: "corge".into(),
            label: None,
            meters: vec![QuotaMeter {
              id: "garply".into(),
              label: None,
              remaining: None,
              resets: None,
              unit: None,
              used: None,
              window: None,
            }],
            state: None,
          },
        ],
      },
    );
  }

  #[test]
  fn session_update() {
    #[track_caller]
    fn case(update: &str, expected: Option<&AgentEvent>) {
      assert_eq!(
        serde_json::from_str::<v1::SessionUpdate>(update)
          .unwrap()
          .normalize()
          .as_ref(),
        expected,
      );
    }

    case(
      r#"{"sessionUpdate":"agent_message_chunk","content":{"type":"text","text":"foo"}}"#,
      Some(&AgentEvent::MessageChunk { text: "foo".into() }),
    );

    case(
      r#"{"sessionUpdate":"agent_thought_chunk","content":{"type":"text","text":"foo"}}"#,
      Some(&AgentEvent::ThoughtChunk { text: "foo".into() }),
    );

    case(
      r#"{"sessionUpdate":"plan","entries":[{"content":"foo","priority":"high","status":"in_progress"}]}"#,
      Some(&AgentEvent::Plan {
        entries: vec![PlanEntry {
          content: "foo".into(),
          status: PlanStatus::InProgress,
        }],
      }),
    );

    case(
      r#"{"sessionUpdate":"tool_call","toolCallId":"foo","title":"bar","kind":"edit","rawInput":{"baz":1},"locations":[{"path":"/qux"}],"content":[{"type":"diff","path":"/qux","oldText":"a","newText":"b"},{"type":"content","content":{"type":"text","text":"bob"}},{"type":"terminal","terminalId":"t"}]}"#,
      Some(&AgentEvent::ToolCall {
        detail: ToolDetail {
          content: vec![
            ToolContent::Diff {
              new: "b".into(),
              old: Some("a".into()),
              path: "/qux".into(),
            },
            ToolContent::Text { text: "bob".into() },
            ToolContent::Terminal { id: "t".into() },
          ],
          input: Some(r#"{"baz":1}"#.into()),
          kind: ToolKind::Edit,
          locations: vec!["/qux".into()],
        },
        id: "foo".into(),
        status: ToolCallStatus::Pending,
        title: "bar".into(),
      }),
    );

    case(
      r#"{"sessionUpdate":"tool_call_update","toolCallId":"foo","status":"completed"}"#,
      Some(&AgentEvent::ToolCallUpdate {
        detail: ToolDetail::default(),
        id: "foo".into(),
        status: Some(ToolCallStatus::Completed),
        title: None,
      }),
    );

    case(
      r#"{"sessionUpdate":"tool_call","toolCallId":"foo","title":"cd bar; baz","kind":"other","rawInput":{"command":"cd bar; baz"}}"#,
      Some(&AgentEvent::ToolCall {
        detail: ToolDetail {
          content: Vec::new(),
          input: Some(r#"{"command":"cd bar; baz"}"#.into()),
          kind: ToolKind::Execute,
          locations: Vec::new(),
        },
        id: "foo".into(),
        status: ToolCallStatus::Pending,
        title: "cd bar; baz".into(),
      }),
    );

    case(
      r#"{"sessionUpdate":"tool_call_update","toolCallId":"foo","rawInput":{"command":"bar"}}"#,
      Some(&AgentEvent::ToolCallUpdate {
        detail: ToolDetail {
          input: Some(r#"{"command":"bar"}"#.into()),
          kind: ToolKind::Execute,
          ..ToolDetail::default()
        },
        id: "foo".into(),
        status: None,
        title: None,
      }),
    );

    case(
      r#"{"sessionUpdate":"user_message_chunk","content":{"type":"text","text":"foo"}}"#,
      None,
    );
  }
}
