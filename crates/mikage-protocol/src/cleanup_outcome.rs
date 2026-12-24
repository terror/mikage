use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, VariantNames)]
#[serde(rename_all = "kebab-case", tag = "type")]
#[strum(serialize_all = "kebab-case")]
pub enum CleanupOutcome {
  Failed { message: String },
  Kept { reason: String },
  Removed { bytes: u64 },
}
