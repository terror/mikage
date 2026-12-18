use super::*;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProbeStatus {
  Error,
  Ready,
  Unauthenticated,
}
