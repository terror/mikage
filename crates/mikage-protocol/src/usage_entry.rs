use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct UsageEntry {
  pub at: Timestamp,
  pub harness: HarnessName,
  pub run: RunId,
  pub session: SessionId,
  pub usage: Usage,
}
