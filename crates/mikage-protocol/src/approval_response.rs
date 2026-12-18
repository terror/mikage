use super::*;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum ApprovalResponse {
  Answered { text: String },
  Declined,
  Selected { option: String },
}
