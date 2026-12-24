use super::*;

#[derive(
  Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, VariantNames,
)]
#[serde(rename_all = "kebab-case")]
#[strum(serialize_all = "kebab-case")]
pub enum JobKind {
  Command,
  Other,
  Subagent,
}
