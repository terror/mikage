use super::*;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Probe {
  pub account: Option<String>,
  pub auth: Vec<AuthMethod>,
  pub message: Option<String>,
  pub options: Vec<ConfigOption>,
  pub status: ProbeStatus,
  pub support: Option<Support>,
  pub version: Option<String>,
}
