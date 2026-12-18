use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum Response {
  Done,
  RunStarted { run: RunId },
  SessionStarted { session: SessionId },
  ThreadCreated { thread: ThreadId },
}
