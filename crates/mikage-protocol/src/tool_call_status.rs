use super::*;

#[derive(
  Clone, Copy, Debug, Deserialize, PartialEq, Serialize, VariantNames,
)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum ToolCallStatus {
  Completed,
  Failed,
  InProgress,
  Pending,
}
