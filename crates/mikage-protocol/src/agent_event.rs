use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum AgentEvent {
  MessageChunk {
    text: String,
  },
  ThoughtChunk {
    text: String,
  },
  ToolCall {
    id: String,
    status: ToolCallStatus,
    title: String,
  },
  ToolCallUpdate {
    id: String,
    status: Option<ToolCallStatus>,
    title: Option<String>,
  },
}
