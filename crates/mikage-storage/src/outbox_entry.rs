use super::*;

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct OutboxEntry {
  pub(crate) attempts: u32,
  pub(crate) available: Timestamp,
  pub(crate) command: CommandId,
  pub(crate) effect: String,
  pub(crate) error: Option<String>,
  pub(crate) status: OutboxStatus,
  pub(crate) thread: Option<ThreadId>,
}

impl redb::Value for OutboxEntry {
  type AsBytes<'a>
    = Vec<u8>
  where
    Self: 'a;

  type SelfType<'a>
    = Self
  where
    Self: 'a;

  fn as_bytes<'a, 'b: 'a>(value: &'a Self::SelfType<'b>) -> Self::AsBytes<'a>
  where
    Self: 'b,
  {
    serde_json::to_vec(value).unwrap()
  }

  fn fixed_width() -> Option<usize> {
    None
  }

  fn from_bytes<'a>(data: &'a [u8]) -> Self::SelfType<'a>
  where
    Self: 'a,
  {
    serde_json::from_slice(data).unwrap()
  }

  fn type_name() -> TypeName {
    TypeName::new("mikage::OutboxEntry")
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn format() {
    #[track_caller]
    fn case(status: OutboxStatus, expected: &str) {
      assert_eq!(
        serde_json::to_value(OutboxEntry {
          attempts: 1,
          available: Timestamp::from(2),
          command: "00000000-0000-0000-0000-000000000003".parse().unwrap(),
          effect: "foo".into(),
          error: Some("bar".into()),
          status,
          thread: Some("00000000-0000-0000-0000-000000000004".parse().unwrap()),
        })
        .unwrap(),
        serde_json::json!({
          "attempts": 1,
          "available": 2,
          "command": "00000000-0000-0000-0000-000000000003",
          "effect": "foo",
          "error": "bar",
          "status": expected,
          "thread": "00000000-0000-0000-0000-000000000004",
        }),
      );
    }

    case(OutboxStatus::Done, "done");
    case(OutboxStatus::Failed, "failed");
    case(OutboxStatus::Pending, "pending");
    case(OutboxStatus::Running, "running");
  }
}
