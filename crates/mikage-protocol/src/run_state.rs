use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum RunState {
  Cancelled,
  Completed { stop_reason: StopReason },
  Failed { message: String },
  Queued,
  Running,
}
