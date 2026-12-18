use super::*;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum ApprovalState {
  Expired { reason: String },
  Pending,
  Resolved { response: ApprovalResponse },
}
