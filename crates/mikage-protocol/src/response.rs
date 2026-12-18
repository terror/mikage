use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum Response {
  Done,
  Harnesses { harnesses: Vec<HarnessName> },
  ProjectOpened { project: ProjectId },
  RunQueued { run: RunId },
  RunStarted { run: RunId },
  SessionStarted { session: SessionId },
  ThreadCreated { thread: ThreadId },
}
