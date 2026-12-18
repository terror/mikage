use super::*;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ApprovalOption {
  pub id: String,
  pub kind: ApprovalOptionKind,
  pub name: String,
}
