use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ClientMessage {
  pub command: Command,
  pub id: u64,
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn serialization() {
    assert_eq!(
      serde_json::to_string(&ClientMessage {
        command: Command::CreateThread {
          repository: "/foo".into(),
          title: "bar".into(),
        },
        id: 0,
      })
      .unwrap(),
      r#"{"command":{"type":"create-thread","repository":"/foo","title":"bar"},"id":0}"#,
    );
  }
}
