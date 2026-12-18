use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum Item {
  Message {
    text: String,
  },
  Plan {
    entries: Vec<PlanEntry>,
  },
  Thought {
    text: String,
  },
  ToolCall {
    #[serde(default, skip_serializing_if = "ToolDetail::is_empty")]
    detail: ToolDetail,
    id: String,
    status: ToolCallStatus,
    title: String,
  },
}
