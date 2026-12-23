use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum AgentEvent {
  Compaction {
    id: String,
    state: CompactionState,
  },
  MessageChunk {
    text: String,
  },
  Plan {
    entries: Vec<PlanEntry>,
  },
  Retry(Retry),
  ThoughtChunk {
    text: String,
  },
  ToolCall {
    #[serde(default, skip_serializing_if = "ToolDetail::is_empty")]
    detail: ToolDetail,
    id: String,
    status: ToolCallStatus,
    title: String,
  },
  ToolCallUpdate {
    #[serde(default, skip_serializing_if = "ToolDetail::is_empty")]
    detail: ToolDetail,
    id: String,
    status: Option<ToolCallStatus>,
    title: Option<String>,
  },
}
