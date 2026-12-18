use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ClientMessage {
  pub id: u64,
  pub request: Request,
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn serialization() {
    assert_eq!(
      serde_json::to_string(&ClientMessage {
        id: 0,
        request: Request::CreateThread {
          repository: "/foo".into(),
          title: "bar".into(),
        },
      })
      .unwrap(),
      r#"{"id":0,"request":{"type":"create-thread","repository":"/foo","title":"bar"}}"#,
    );
  }
}
