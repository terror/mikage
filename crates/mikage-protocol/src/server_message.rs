use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum ServerMessage {
  Error { id: u64, message: String },
  Event(Record),
  Hello(Hello),
  Response { id: u64, response: Response },
  SetupTail { tail: SetupTail },
  Tail { tail: Tail },
  Update { update: Update },
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn serialization() {
    #[track_caller]
    fn case(message: &ServerMessage, expected: &str) {
      assert_eq!(serde_json::to_string(message).unwrap(), expected);
    }

    case(
      &ServerMessage::Event(Record {
        at: Some(Timestamp::from(1)),
        event: Event::ThreadClosed {
          id: "00000000-0000-0000-0000-000000000000".parse().unwrap(),
        },
        sequence: 1,
      }),
      r#"{"type":"event","at":1,"event":{"type":"thread-closed","id":"00000000-0000-0000-0000-000000000000"},"sequence":1}"#,
    );

    case(
      &ServerMessage::Hello(Hello {
        build: "foo".into(),
        pid: 1,
        version: "bar".into(),
      }),
      r#"{"type":"hello","build":"foo","pid":1,"version":"bar"}"#,
    );

    case(
      &ServerMessage::Response {
        id: 0,
        response: Response::RunQueued {
          run: "00000000-0000-0000-0000-000000000000".parse().unwrap(),
        },
      },
      r#"{"type":"response","id":0,"response":{"type":"run-queued","run":"00000000-0000-0000-0000-000000000000"}}"#,
    );
  }
}
