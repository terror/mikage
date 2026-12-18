use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum Item {
  Message {
    text: String,
  },
  Thought {
    text: String,
  },
  ToolCall {
    id: String,
    status: ToolCallStatus,
    title: String,
  },
}
