use super::*;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ApprovalState {
  Expired { reason: String },
  Pending,
  Resolved { response: ApprovalResponse },
}
