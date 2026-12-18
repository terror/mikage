use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum Response {
  Done,
  Prompted { stop_reason: StopReason },
  SessionStarted { session: SessionId },
  ThreadCreated { thread: ThreadId },
}
