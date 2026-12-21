use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case", tag = "type")]
pub enum CleanupOutcome {
  Failed { message: String },
  Kept { reason: String },
  Removed { bytes: u64 },
}
