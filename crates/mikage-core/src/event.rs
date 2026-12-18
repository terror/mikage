use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum Event {
  ApprovalRequested {
    id: ApprovalId,
    session: SessionId,
    title: String,
  },
  ApprovalResolved {
    decision: Decision,
    id: ApprovalId,
  },
  SessionEnded {
    id: SessionId,
  },
  SessionStarted {
    harness: HarnessName,
    id: SessionId,
    task: TaskId,
  },
  TaskClosed {
    id: TaskId,
  },
  TaskCreated {
    id: TaskId,
    title: String,
  },
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn serialization() {
    assert_eq!(
      serde_json::to_string(&Event::TaskCreated {
        id: "00000000-0000-0000-0000-000000000000".parse().unwrap(),
        title: "foo".into(),
      })
      .unwrap(),
      r#"{"type":"task-created","id":"00000000-0000-0000-0000-000000000000","title":"foo"}"#,
    );
  }
}
