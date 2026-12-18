use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Approval {
  pub options: Vec<ApprovalOption>,
  pub response: Option<ApprovalResponse>,
  pub session: SessionId,
  pub title: String,
}
