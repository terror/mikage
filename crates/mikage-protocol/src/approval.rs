use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Approval {
  pub input: bool,
  pub options: Vec<ApprovalOption>,
  pub session: SessionId,
  pub state: ApprovalState,
  pub title: String,
}
