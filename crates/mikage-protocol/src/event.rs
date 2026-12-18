use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum Event {
  ApprovalRequested {
    id: ApprovalId,
    options: Vec<ApprovalOption>,
    session: SessionId,
    title: String,
  },
  ApprovalResolved {
    id: ApprovalId,
    response: ApprovalResponse,
  },
  RunCompleted {
    id: RunId,
    response: String,
    stop_reason: StopReason,
  },
  RunFailed {
    id: RunId,
    message: String,
    response: String,
  },
  RunStarted {
    id: RunId,
    prompt: String,
    session: SessionId,
  },
  SessionEnded {
    id: SessionId,
  },
  SessionStarted {
    harness: HarnessName,
    id: SessionId,
    thread: ThreadId,
  },
  ThreadClosed {
    id: ThreadId,
  },
  ThreadCreated {
    id: ThreadId,
    repository: Utf8PathBuf,
    title: String,
    worktree: Utf8PathBuf,
  },
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn serialization() {
    assert_eq!(
      serde_json::to_string(&Event::ThreadCreated {
        id: "00000000-0000-0000-0000-000000000000".parse().unwrap(),
        repository: "/foo".into(),
        title: "bar".into(),
        worktree: "/baz".into(),
      })
      .unwrap(),
      r#"{"type":"thread-created","id":"00000000-0000-0000-0000-000000000000","repository":"/foo","title":"bar","worktree":"/baz"}"#,
    );
  }
}
