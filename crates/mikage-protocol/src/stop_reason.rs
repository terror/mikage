use super::*;

#[derive(
  Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, VariantNames,
)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum StopReason {
  Cancelled,
  EndTurn,
  MaxTokens,
  MaxTurnRequests,
  Other,
  Refusal,
}
