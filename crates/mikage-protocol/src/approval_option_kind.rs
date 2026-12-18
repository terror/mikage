use super::*;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ApprovalOptionKind {
  AllowAlways,
  AllowOnce,
  Other,
  RejectAlways,
  RejectOnce,
}
