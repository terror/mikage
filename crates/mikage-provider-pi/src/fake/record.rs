use super::*;

#[derive(Serialize)]
#[serde(
  rename_all = "snake_case",
  rename_all_fields = "camelCase",
  tag = "type"
)]
pub(crate) enum Record {
  AgentSettled {
    aborted: bool,
  },
  AgentStart,
  AutoRetryEnd {
    attempt: u32,
    final_error: Option<&'static str>,
    success: bool,
  },
  AutoRetryStart {
    attempt: u32,
    delay_ms: u64,
    error_message: &'static str,
    max_attempts: u32,
  },
  CompactionEnd {
    aborted: bool,
    result: Compacted,
  },
  CompactionStart,
  ExtensionUiRequest {
    id: &'static str,
    message: Option<&'static str>,
    method: &'static str,
    title: &'static str,
  },
  MessageEnd {
    message: Message,
  },
  MessageUpdate {
    assistant_message_event: Delta,
  },
  QueueUpdate {
    follow_up: &'static [&'static str],
    steering: &'static [&'static str],
  },
  Response {
    data: Option<Data>,
    error: Option<String>,
    id: String,
    success: bool,
  },
  ToolExecutionEnd {
    is_error: bool,
    result: CallResult,
    tool_call_id: &'static str,
    tool_name: &'static str,
  },
  ToolExecutionStart {
    args: CallArgs,
    tool_call_id: &'static str,
    tool_name: &'static str,
  },
}

impl Record {
  pub(crate) const CONFIRM: Self = Self::ExtensionUiRequest {
    id: "bar",
    message: None,
    method: "confirm",
    title: "baz",
  };

  pub(crate) const GATE: Self = Self::ExtensionUiRequest {
    id: "bar",
    message: Some(Pi::GATE),
    method: "confirm",
    title: "baz",
  };

  pub(crate) fn read() -> [Self; 2] {
    [
      Self::ToolExecutionStart {
        args: CallArgs { path: "foo" },
        tool_call_id: "foo",
        tool_name: "read",
      },
      Self::ToolExecutionEnd {
        is_error: false,
        result: CallResult {
          content: [Text::Text { text: "bar" }],
        },
        tool_call_id: "foo",
        tool_name: "read",
      },
    ]
  }

  pub(crate) fn rejected(id: String, error: &Error) -> Self {
    Self::Response {
      data: None,
      error: Some(error.to_string()),
      id,
      success: false,
    }
  }
}
