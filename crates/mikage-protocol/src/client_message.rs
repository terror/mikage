use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum ClientMessage {
  Command {
    command: Command,
    id: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    request: Option<CommandId>,
  },
  Shutdown {
    id: u64,
  },
  Subscribe {
    after: Option<u64>,
    id: u64,
  },
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn serialization() {
    #[track_caller]
    fn case(message: &ClientMessage, expected: &str) {
      assert_eq!(serde_json::to_string(message).unwrap(), expected);
    }

    case(
      &ClientMessage::Command {
        command: Command::CreateThread {
          base: None,
          project: "00000000-0000-0000-0000-000000000000".parse().unwrap(),
          title: "bar".into(),
        },
        id: 0,
        request: Some("00000000-0000-0000-0000-000000000001".parse().unwrap()),
      },
      r#"{"type":"command","command":{"type":"create-thread","project":"00000000-0000-0000-0000-000000000000","title":"bar"},"id":0,"request":"00000000-0000-0000-0000-000000000001"}"#,
    );

    case(
      &ClientMessage::Subscribe {
        after: Some(1),
        id: 0,
      },
      r#"{"type":"subscribe","after":1,"id":0}"#,
    );
  }
}
