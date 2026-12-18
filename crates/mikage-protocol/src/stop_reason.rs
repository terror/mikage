use super::*;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum StopReason {
  Cancelled,
  EndTurn,
  MaxTokens,
  MaxTurnRequests,
  Other,
  Refusal,
}
