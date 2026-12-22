use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Ask {
  pub detail: ToolDetail,
  pub input: bool,
  pub options: Vec<ApprovalOption>,
  pub title: String,
}
