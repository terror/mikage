use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Approval {
  pub decision: Option<Decision>,
  pub session: SessionId,
  pub title: String,
}
