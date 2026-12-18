use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum ServerMessage {
  Error { id: u64, message: String },
  Event(Record),
  Response { id: u64, response: Response },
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
        event: Event::ThreadClosed {
          id: "00000000-0000-0000-0000-000000000000".parse().unwrap(),
        },
        sequence: 1,
      }),
      r#"{"type":"event","event":{"type":"thread-closed","id":"00000000-0000-0000-0000-000000000000"},"sequence":1}"#,
    );

    case(
      &ServerMessage::Response {
        id: 0,
        response: Response::Prompted {
          stop_reason: StopReason::EndTurn,
        },
      },
      r#"{"type":"response","id":0,"response":{"type":"prompted","stop_reason":"end-turn"}}"#,
    );
  }
}
