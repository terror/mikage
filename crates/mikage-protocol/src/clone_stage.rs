use super::*;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CloneStage {
  CheckingOut,
  Connecting,
  Counting,
  Receiving,
  Resolving,
}
