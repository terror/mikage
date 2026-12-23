use super::*;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub(crate) enum Record {
  AgentSettled {
    aborted: bool,
  },
  AgentStart,
  AutoRetryEnd {
    attempt: u32,
    #[serde(rename = "finalError")]
    error: Option<String>,
    success: bool,
  },
  AutoRetryStart {
    attempt: u32,
    #[serde(rename = "delayMs")]
    delay: u64,
    #[serde(rename = "errorMessage")]
    error: String,
    #[serde(rename = "maxAttempts")]
    limit: u32,
  },
  CompactionEnd {
    aborted: bool,
    #[serde(rename = "errorMessage")]
    error: Option<String>,
    result: Option<CompactionResult>,
  },
  CompactionStart,
  ExtensionUiRequest {
    id: String,
    message: Option<String>,
    method: DialogMethod,
    #[serde(default)]
    options: Vec<String>,
    title: Option<String>,
  },
  MessageEnd {
    message: Message,
  },
  MessageUpdate {
    #[serde(rename = "assistantMessageEvent")]
    update: Update,
  },
  QueueUpdate {
    steering: Vec<String>,
  },
  Response(Response),
  ToolExecutionEnd {
    #[serde(rename = "isError")]
    error: bool,
    result: ToolResult,
    #[serde(rename = "toolCallId")]
    tool: String,
  },
  ToolExecutionStart {
    args: Value,
    #[serde(rename = "toolName")]
    name: String,
    #[serde(rename = "toolCallId")]
    tool: String,
  },
  #[serde(other)]
  Unknown,
}
