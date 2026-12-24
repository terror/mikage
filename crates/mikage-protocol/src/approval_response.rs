use super::*;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, VariantNames)]
#[serde(rename_all = "kebab-case", tag = "type")]
#[strum(serialize_all = "kebab-case")]
pub enum ApprovalResponse {
  Answered { text: String },
  Declined,
  Selected { option: String },
}
