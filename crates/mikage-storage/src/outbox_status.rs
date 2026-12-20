use super::*;

#[derive(Clone, Copy, Debug, IntoStaticStr, PartialEq)]
#[strum(serialize_all = "lowercase")]
pub(crate) enum OutboxStatus {
  Done,
  Failed,
  Pending,
  Running,
}

impl ToSql for OutboxStatus {
  fn to_sql(&self, assign: Assign) -> rusqlite::Result<()> {
    <&str>::from(self).to_sql(assign)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn stored() {
    #[track_caller]
    fn case(status: OutboxStatus, expected: &str) {
      assert_eq!(<&str>::from(status), expected);
    }

    case(OutboxStatus::Done, "done");
    case(OutboxStatus::Failed, "failed");
    case(OutboxStatus::Pending, "pending");
    case(OutboxStatus::Running, "running");
  }
}
