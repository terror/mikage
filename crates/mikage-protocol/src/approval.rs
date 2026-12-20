use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Approval {
  pub detail: ToolDetail,
  pub index: usize,
  pub input: bool,
  pub options: Vec<ApprovalOption>,
  pub run: Option<RunId>,
  pub session: SessionId,
  pub state: ApprovalState,
  pub title: String,
}
