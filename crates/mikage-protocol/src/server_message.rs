use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum ServerMessage {
  Error { id: u64, message: String },
  Event { event: Event },
  Response { id: u64, response: Response },
  Update { update: Update },
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn serialization() {
    assert_eq!(
      serde_json::to_string(&ServerMessage::Response {
        id: 0,
        response: Response::Prompted {
          stop_reason: StopReason::EndTurn,
        },
      })
      .unwrap(),
      r#"{"type":"response","id":0,"response":{"type":"prompted","stop_reason":"end-turn"}}"#,
    );
  }
}
