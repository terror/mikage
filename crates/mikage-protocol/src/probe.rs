use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Probe {
  pub auth: Vec<AuthMethod>,
  pub message: Option<String>,
  pub status: ProbeStatus,
  pub version: Option<String>,
}
