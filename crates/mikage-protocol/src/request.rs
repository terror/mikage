use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum Request {
  CloseThread {
    thread: ThreadId,
  },
  CreateThread {
    repository: Utf8PathBuf,
    title: String,
  },
  EndSession {
    session: SessionId,
  },
  Prompt {
    session: SessionId,
    text: String,
  },
  Resolve {
    approval: ApprovalId,
    decision: Decision,
  },
  StartSession {
    harness: HarnessName,
    thread: ThreadId,
  },
}
