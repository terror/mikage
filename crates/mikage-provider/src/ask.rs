use super::*;

#[derive(Debug)]
pub struct Ask {
  pub detail: ToolDetail,
  pub input: bool,
  pub options: Vec<ApprovalOption>,
  pub title: String,
}
